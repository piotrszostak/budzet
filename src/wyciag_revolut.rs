//! Czytnik wyciągu CSV z aplikacji Revolut („Account statement”, UTF-8, separator `,`).
//! Plik nie ma numerów transakcji ani okresu w nagłówku; kolumny rozpoznawane po nazwach
//! (angielskich albo polskich), więc ich kolejność nie ma znaczenia.

use crate::data::Data;
use crate::wyciag::{Bank, BladWyciagu, OdczytanyWyciag, Transakcja};

/// Nazwy kolumn w eksporcie angielskim i polskim.
const TYP: &[&str] = &["Type", "Typ"];
const PRODUKT: &[&str] = &["Product", "Produkt"];
const DATA_ROZPOCZECIA: &[&str] = &["Started Date", "Data rozpoczęcia"];
const OPIS: &[&str] = &["Description", "Opis"];
const KWOTA: &[&str] = &["Amount", "Kwota"];
const OPLATA: &[&str] = &["Fee", "Opłata"];
const WALUTA: &[&str] = &["Currency", "Waluta"];
const STAN: &[&str] = &["State", "Stan"];

/// Położenie potrzebnych kolumn w wierszu.
struct Kolumny {
    liczba: usize,
    typ: usize,
    produkt: usize,
    data: usize,
    opis: usize,
    kwota: usize,
    oplata: usize,
    waluta: usize,
    stan: usize,
}

impl Kolumny {
    /// `None`, gdy nagłówek nie ma wszystkich kolumn Revoluta.
    fn z_naglowka(pola: &[String]) -> Option<Kolumny> {
        let indeks = |nazwy: &[&str]| pola.iter().position(|pole| nazwy.contains(&pole.trim()));
        Some(Kolumny {
            liczba: pola.len(),
            typ: indeks(TYP)?,
            produkt: indeks(PRODUKT)?,
            data: indeks(DATA_ROZPOCZECIA)?,
            opis: indeks(OPIS)?,
            kwota: indeks(KWOTA)?,
            oplata: indeks(OPLATA)?,
            waluta: indeks(WALUTA)?,
            stan: indeks(STAN)?,
        })
    }
}

/// `None` – to nie jest plik tego banku; `Some(...)` – rozpoznany i odczytany (albo błąd).
pub fn odczytaj(bajty: &[u8]) -> Option<Result<OdczytanyWyciag, BladWyciagu>> {
    let tekst = String::from_utf8_lossy(bajty);
    let tekst = tekst.strip_prefix('\u{feff}').unwrap_or(&tekst);
    let mut linie = tekst
        .lines()
        .enumerate()
        .filter(|(_, linia)| !linia.trim().is_empty());
    let (_, naglowek) = linie.next()?;
    let kolumny = Kolumny::z_naglowka(&pola_csv(naglowek)?)?;

    let mut transakcje = Vec::new();
    for (indeks, linia) in linie {
        let numer = indeks + 1;
        match transakcja_z_wiersza(linia, &kolumny) {
            Some(Some(transakcja)) => transakcje.push(transakcja),
            Some(None) => {}
            None => return Some(Err(BladWyciagu::BlednyWiersz { numer })),
        }
    }

    let od = transakcje.iter().map(|t| t.data).min();
    let do_ = transakcje.iter().map(|t| t.data).max();
    Some(match (od, do_) {
        (Some(od), Some(do_)) => Ok(OdczytanyWyciag {
            bank: Bank::Revolut,
            od,
            do_,
            transakcje,
        }),
        _ => Err(BladWyciagu::Pusty),
    })
}

/// `None` – wiersz uszkodzony; `Some(None)` – wiersz pominięty (cofnięty albo odrzucony).
fn transakcja_z_wiersza(linia: &str, kolumny: &Kolumny) -> Option<Option<Transakcja>> {
    let pola = pola_csv(linia)?;
    if pola.len() != kolumny.liczba {
        return None;
    }
    // REVERTED (cofnięta przez bank albo sklep) i DECLINED / FAILED (nieudana) nie ruszyły
    // pieniędzy, więc nie są transakcjami. Nieznany stan to błąd, a nie zgadywanie.
    let zaksiegowana = match pola[kolumny.stan].trim() {
        "COMPLETED" => true,
        "PENDING" => false,
        "REVERTED" | "DECLINED" | "FAILED" => return Some(None),
        _ => return None,
    };
    let typ = pola[kolumny.typ].trim();
    let kwota_gr = grosze(&pola[kolumny.kwota])? - grosze(&pola[kolumny.oplata])?;
    let waluta = pola[kolumny.waluta].trim();
    if waluta.is_empty() {
        return None;
    }
    Some(Some(Transakcja {
        numer: None,
        data: data_z_poczatku(&pola[kolumny.data])?,
        kwota_gr,
        waluta: waluta.to_string(),
        kontrahent: zwin_spacje(&pola[kolumny.opis]),
        tytul: typ.to_string(),
        konto: pola[kolumny.produkt].trim().to_string(),
        zaksiegowana,
        wlasny_przelew: wlasny_przelew(typ),
    }))
}

/// Doładowanie (z karty albo konta w innym banku) i wymiana walut przenoszą pieniądze
/// między własnymi kontami. Przelewy (TRANSFER) zostają zwykłymi transakcjami: z opisu
/// nie da się pewnie odróżnić przelewu do siebie od przelewu do kogoś innego.
fn wlasny_przelew(typ: &str) -> bool {
    let typ = typ.to_uppercase().replace([' ', '-'], "_");
    matches!(typ.as_str(), "TOPUP" | "TOP_UP" | "EXCHANGE")
}

/// Pola jednej linijki CSV: separator `,`, pole w cudzysłowach może mieć przecinki,
/// a `""` w środku to jeden cudzysłów. `None` przy niezamkniętym cudzysłowie.
fn pola_csv(linia: &str) -> Option<Vec<String>> {
    let mut pola = Vec::new();
    let mut pole = String::new();
    let mut w_cudzyslowie = false;
    let mut znaki = linia.chars().peekable();
    while let Some(znak) = znaki.next() {
        match (znak, w_cudzyslowie) {
            ('"', true) if znaki.peek() == Some(&'"') => {
                znaki.next();
                pole.push('"');
            }
            ('"', true) => w_cudzyslowie = false,
            ('"', false) if pole.is_empty() => w_cudzyslowie = true,
            (',', false) => pola.push(std::mem::take(&mut pole)),
            _ => pole.push(znak),
        }
    }
    if w_cudzyslowie {
        return None;
    }
    pola.push(pole);
    Some(pola)
}

/// „-12.50” → -1250. Najwyżej dwie cyfry po kropce.
fn grosze(tekst: &str) -> Option<i64> {
    let tekst = tekst.trim();
    let (ujemna, bez_znaku) = match tekst.strip_prefix('-') {
        Some(reszta) => (true, reszta),
        None => (false, tekst),
    };
    let (zlote, ulamek) = bez_znaku.split_once('.').unwrap_or((bez_znaku, ""));
    let same_cyfry = |czesc: &str| czesc.bytes().all(|b| b.is_ascii_digit());
    if zlote.is_empty() || ulamek.len() > 2 || !same_cyfry(zlote) || !same_cyfry(ulamek) {
        return None;
    }
    let zlote: i64 = zlote.parse().ok()?;
    let ulamek: i64 = format!("{ulamek:0<2}").parse().ok()?;
    let wartosc = zlote.checked_mul(100)?.checked_add(ulamek)?;
    Some(if ujemna { -wartosc } else { wartosc })
}

/// Dzień z „RRRR-MM-DD GG:MM:SS” (godzina pomijana).
fn data_z_poczatku(tekst: &str) -> Option<Data> {
    let dzien = tekst.trim().split(' ').next()?;
    let mut czesci = dzien.split('-');
    let mut liczba = |cyfr: usize| {
        let czesc = czesci.next()?;
        (czesc.len() == cyfr && czesc.bytes().all(|b| b.is_ascii_digit()))
            .then(|| czesc.parse::<u32>().ok())
            .flatten()
    };
    let data = Data::new(liczba(4)? as i32, liczba(2)?, liczba(2)?);
    (czesci.next().is_none() && data.istnieje()).then_some(data)
}

fn zwin_spacje(tekst: &str) -> String {
    tekst.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod testy {
    use super::*;
    use crate::data::Data;
    use crate::wyciag::{Bank, Transakcja};

    const NAGLOWEK: &str =
        "Type,Product,Started Date,Completed Date,Description,Amount,Fee,Currency,State,Balance";

    fn transakcja(
        data: Data,
        kwota_gr: i64,
        waluta: &str,
        kontrahent: &str,
        tytul: &str,
        zaksiegowana: bool,
        wlasny_przelew: bool,
    ) -> Transakcja {
        Transakcja {
            numer: None,
            data,
            kwota_gr,
            waluta: waluta.to_string(),
            kontrahent: kontrahent.to_string(),
            tytul: tytul.to_string(),
            konto: "Current".to_string(),
            zaksiegowana,
            wlasny_przelew,
        }
    }

    fn odczytaj_tekst(tekst: &str) -> Option<Result<OdczytanyWyciag, BladWyciagu>> {
        odczytaj(tekst.as_bytes())
    }

    #[test]
    fn przyklad_daje_transakcje_bez_cofnietych_i_odrzuconych() {
        let przyklad = String::from_utf8(przyklad_albo_pomin!("revolut.csv")).unwrap();
        let wyciag = odczytaj_tekst(&przyklad).unwrap().unwrap();
        assert_eq!(wyciag.bank, Bank::Revolut);
        assert_eq!(
            wyciag.transakcje,
            vec![
                transakcja(
                    Data::new(2026, 10, 2),
                    30_000,
                    "PLN",
                    "Top-up by *0000",
                    "Topup",
                    true,
                    true
                ),
                transakcja(
                    Data::new(2026, 10, 3),
                    -1050,
                    "PLN",
                    "Piekarnia Pod Lipą",
                    "Card Payment",
                    true,
                    false
                ),
                transakcja(
                    Data::new(2026, 10, 9),
                    -4299,
                    "PLN",
                    "Sklep \"Mrówka\", Opole",
                    "Card Payment",
                    false,
                    false
                ),
                transakcja(
                    Data::new(2026, 10, 7),
                    -5025,
                    "PLN",
                    "Exchanged to EUR",
                    "Exchange",
                    true,
                    true
                ),
                transakcja(
                    Data::new(2026, 10, 7),
                    1160,
                    "EUR",
                    "Exchanged from PLN",
                    "Exchange",
                    true,
                    true
                ),
                transakcja(
                    Data::new(2026, 10, 7),
                    -320,
                    "EUR",
                    "Cafe Exemple",
                    "Card Payment",
                    true,
                    false
                ),
                transakcja(
                    Data::new(2026, 10, 1),
                    120_000,
                    "PLN",
                    "Transfer from Jan Testowy",
                    "Transfer",
                    true,
                    false
                ),
            ]
        );
    }

    #[test]
    fn okres_od_najwczesniejszej_do_najpozniejszej_transakcji() {
        let przyklad = String::from_utf8(przyklad_albo_pomin!("revolut.csv")).unwrap();
        let wyciag = odczytaj_tekst(&przyklad).unwrap().unwrap();
        assert_eq!(wyciag.od, Data::new(2026, 10, 1));
        assert_eq!(wyciag.do_, Data::new(2026, 10, 9));
    }

    #[test]
    fn polskie_naglowki_i_koniec_linii_windows() {
        let tekst = "\u{feff}Typ,Produkt,Data rozpoczęcia,Data zakończenia,Opis,Kwota,Opłata,Waluta,Stan,Saldo\r\n\
                     Card Payment,Current,2026-09-30 23:59:59,2026-10-01 00:00:10,Apteka Testowa,-7.5,0.00,PLN,COMPLETED,10.00\r\n";
        let wyciag = odczytaj_tekst(tekst).unwrap().unwrap();
        assert_eq!(
            wyciag.transakcje,
            vec![transakcja(
                Data::new(2026, 9, 30),
                -750,
                "PLN",
                "Apteka Testowa",
                "Card Payment",
                true,
                false
            )]
        );
    }

    #[test]
    fn typy_wielkimi_literami_tez_rozpoznane() {
        let tekst = format!(
            "{NAGLOWEK}\nTOPUP,Current,2026-10-02 08:15:00,2026-10-02 08:15:03,Top-up by *0000,5.00,0.00,PLN,COMPLETED,5.00\n\
             EXCHANGE,Current,2026-10-02 09:00:00,2026-10-02 09:00:00,Exchanged to USD,-5.00,0.00,PLN,COMPLETED,0.00\n"
        );
        let wyciag = odczytaj_tekst(&tekst).unwrap().unwrap();
        assert!(wyciag.transakcje.iter().all(|t| t.wlasny_przelew));
    }

    #[test]
    fn inny_plik_to_nie_revolut() {
        assert_eq!(odczytaj_tekst(""), None);
        assert_eq!(odczytaj_tekst("zwykły tekst\nbez nagłówka"), None);
        assert_eq!(
            odczytaj_tekst("Data transakcji;Data księgowania;Dane kontrahenta;Tytuł;Kwota\n"),
            None
        );
        assert_eq!(odczytaj(&[0xff, 0xfe, 0x00, 0x41]), None);
    }

    #[test]
    fn uszkodzony_wiersz_podaje_numer_linijki() {
        let zla_kwota = format!(
            "{NAGLOWEK}\nTopup,Current,2026-10-02 08:15:00,,Top-up by *0000,5.00,0.00,PLN,COMPLETED,5.00\n\
             Card Payment,Current,2026-10-03 12:40:11,,Sklep,-1O.00,0.00,PLN,COMPLETED,\n"
        );
        assert_eq!(
            odczytaj_tekst(&zla_kwota),
            Some(Err(BladWyciagu::BlednyWiersz { numer: 3 }))
        );

        let za_malo_kolumn = format!("{NAGLOWEK}\nCard Payment,Current,2026-10-03 12:40:11\n");
        assert_eq!(
            odczytaj_tekst(&za_malo_kolumn),
            Some(Err(BladWyciagu::BlednyWiersz { numer: 2 }))
        );

        let niezamkniety_cudzyslow = format!(
            "{NAGLOWEK}\nCard Payment,Current,2026-10-03 12:40:11,,\"Sklep, Opole,-1.00,0.00,PLN,COMPLETED,\n"
        );
        assert_eq!(
            odczytaj_tekst(&niezamkniety_cudzyslow),
            Some(Err(BladWyciagu::BlednyWiersz { numer: 2 }))
        );

        let zla_data = format!(
            "{NAGLOWEK}\nCard Payment,Current,2026-02-30 12:40:11,,Sklep,-1.00,0.00,PLN,COMPLETED,\n"
        );
        assert_eq!(
            odczytaj_tekst(&zla_data),
            Some(Err(BladWyciagu::BlednyWiersz { numer: 2 }))
        );

        let nieznany_stan = format!(
            "{NAGLOWEK}\nCard Payment,Current,2026-10-03 12:40:11,,Sklep,-1.00,0.00,PLN,COŚ,\n"
        );
        assert_eq!(
            odczytaj_tekst(&nieznany_stan),
            Some(Err(BladWyciagu::BlednyWiersz { numer: 2 }))
        );
    }

    #[test]
    fn plik_bez_transakcji_jest_pusty() {
        assert_eq!(
            odczytaj_tekst(&format!("{NAGLOWEK}\n")),
            Some(Err(BladWyciagu::Pusty))
        );
        let same_cofniete = format!(
            "{NAGLOWEK}\nCard Payment,Current,2026-10-06 10:00:00,,Kino,-25.00,0.00,PLN,REVERTED,\n"
        );
        assert_eq!(
            odczytaj_tekst(&same_cofniete),
            Some(Err(BladWyciagu::Pusty))
        );
    }
}
