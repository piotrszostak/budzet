//! Czytnik pliku CSV „Lista transakcji” z bankowości internetowej ING Banku Śląskiego.
//!
//! Układ pliku: Windows-1250, pola rozdzielone `;`, teksty w cudzysłowach, numery w apostrofach.
//! Na górze nagłówek („Wybrane rachunki”, „Zakres dat”, podsumowania), potem wiersz nazw kolumn
//! i transakcje wszystkich wybranych rachunków (kolumna „Konto”), na końcu po pustej linijce uwaga banku.

use crate::data::{Data, dni_w_miesiacu};
use crate::wyciag::{Bank, BladWyciagu, OdczytanyWyciag, Transakcja};

/// `None` – to nie jest plik tego banku; `Some(...)` – rozpoznany i odczytany (albo błąd).
pub fn odczytaj(bajty: &[u8]) -> Option<Result<OdczytanyWyciag, BladWyciagu>> {
    let wiersze = podziel_csv(&dekoduj(bajty));
    let indeks_kolumn = wiersze.iter().position(|w| to_wiersz_kolumn(&w.pola));
    let Some(indeks_kolumn) = indeks_kolumn else {
        return wiersze
            .first()
            .is_some_and(|w| to_pierwsza_linijka_ing(&w.pola))
            .then_some(Err(BladWyciagu::Pusty));
    };
    let (naglowek, reszta) = wiersze.split_at(indeks_kolumn);
    let (wiersz_kolumn, dane) = reszta.split_first()?;
    Some(odczytaj_rozpoznany(naglowek, wiersz_kolumn, dane))
}

fn odczytaj_rozpoznany(
    naglowek: &[WierszCsv],
    wiersz_kolumn: &WierszCsv,
    dane: &[WierszCsv],
) -> Result<OdczytanyWyciag, BladWyciagu> {
    let kolumny = Kolumny::z_wiersza(&wiersz_kolumn.pola).ok_or(BladWyciagu::BlednyWiersz {
        numer: wiersz_kolumn.numer,
    })?;
    let wlasne_rachunki = wlasne_rachunki(naglowek);
    let transakcje = wiersze_tabeli(dane)
        .map(|w| {
            odczytaj_transakcje(&w.pola, &kolumny, &wlasne_rachunki)
                .ok_or(BladWyciagu::BlednyWiersz { numer: w.numer })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let daty = transakcje.iter().map(|t| t.data);
    let (Some(najwczesniejsza), Some(najpozniejsza)) = (daty.clone().min(), daty.max()) else {
        return Err(BladWyciagu::Pusty);
    };
    let (od, do_) = zakres_dat(naglowek).unwrap_or((najwczesniejsza, najpozniejsza));
    Ok(OdczytanyWyciag {
        bank: Bank::Ing,
        od,
        do_,
        transakcje,
    })
}

/// Transakcje to ciąg niepustych wierszy tuż pod nazwami kolumn; pierwsza pusta linijka kończy
/// tabelę (dalej jest już tylko uwaga banku).
fn wiersze_tabeli(dane: &[WierszCsv]) -> impl Iterator<Item = &WierszCsv> {
    dane.iter().take_while(|w| !to_pusty(&w.pola))
}

fn to_pusty(pola: &[String]) -> bool {
    pola.iter().all(|p| p.trim().is_empty())
}

fn to_pierwsza_linijka_ing(pola: &[String]) -> bool {
    pola.first().is_some_and(|p| p.trim() == "Lista transakcji")
        && pola.iter().any(|p| p.contains("ING Bank Śląski"))
}

fn to_wiersz_kolumn(pola: &[String]) -> bool {
    let poczatek: Vec<&str> = pola.iter().take(3).map(|p| p.trim()).collect();
    poczatek == ["Data transakcji", "Data księgowania", "Dane kontrahenta"]
}

/// Położenie potrzebnych kolumn; „Waluta” występuje kilka razy, zawsze tuż za swoją kwotą.
struct Kolumny {
    data_transakcji: usize,
    data_ksiegowania: usize,
    kontrahent: usize,
    tytul: usize,
    nr_rachunku: Option<usize>,
    nr_transakcji: Option<usize>,
    kwota: usize,
    blokada: usize,
    konto: Option<usize>,
}

impl Kolumny {
    fn z_wiersza(pola: &[String]) -> Option<Kolumny> {
        let szukaj = |nazwa: &str| pola.iter().position(|p| p.trim() == nazwa);
        Some(Kolumny {
            data_transakcji: szukaj("Data transakcji")?,
            data_ksiegowania: szukaj("Data księgowania")?,
            kontrahent: szukaj("Dane kontrahenta")?,
            tytul: szukaj("Tytuł")?,
            nr_rachunku: szukaj("Nr rachunku"),
            nr_transakcji: szukaj("Nr transakcji"),
            kwota: szukaj("Kwota transakcji (waluta rachunku)")?,
            blokada: szukaj("Kwota blokady/zwolnienie blokady")?,
            konto: szukaj("Konto"),
        })
    }
}

fn odczytaj_transakcje(
    pola: &[String],
    kolumny: &Kolumny,
    wlasne_rachunki: &[String],
) -> Option<Transakcja> {
    let pole = |indeks: usize| pola.get(indeks).map_or("", |p| p.trim());
    let pole_opcjonalne = |indeks: Option<usize>| indeks.map_or("", pole);

    let data = data_z_tekstu(pole(kolumny.data_transakcji))?;
    let data_ksiegowania = pole(kolumny.data_ksiegowania);
    if !data_ksiegowania.is_empty() {
        data_z_tekstu(data_ksiegowania)?;
    }
    // Transakcja w toku ma kwotę tylko w kolumnie blokady.
    let (indeks_kwoty, zaksiegowana) = if !pole(kolumny.kwota).is_empty() {
        (kolumny.kwota, !data_ksiegowania.is_empty())
    } else {
        (kolumny.blokada, false)
    };
    let kwota_gr = kwota_w_groszach(pole(indeks_kwoty))?;
    let waluta = pole(indeks_kwoty + 1);
    if waluta.is_empty() {
        return None;
    }

    let kontrahent = zwin_spacje(pole(kolumny.kontrahent));
    let rachunek_kontrahenta = numer_rachunku(pole_opcjonalne(kolumny.nr_rachunku));
    let wlasny_przelew = kontrahent.to_lowercase().starts_with("revolut")
        || rachunek_kontrahenta.is_some_and(|nr| wlasne_rachunki.contains(&nr));
    let numer = pole_opcjonalne(kolumny.nr_transakcji)
        .trim_matches('\'')
        .trim();

    Some(Transakcja {
        numer: (!numer.is_empty()).then(|| numer.to_string()),
        data,
        kwota_gr,
        waluta: waluta.to_string(),
        kontrahent,
        tytul: zwin_spacje(pole(kolumny.tytul)),
        konto: zwin_spacje(pole_opcjonalne(kolumny.konto)),
        zaksiegowana,
        wlasny_przelew,
    })
}

/// Numery rachunków spod „Wybrane rachunki:” – przelew na któryś z nich to przelew własny.
fn wlasne_rachunki(naglowek: &[WierszCsv]) -> Vec<String> {
    naglowek
        .iter()
        .skip_while(|w| w.pola.first().map(|p| p.trim()) != Some("Wybrane rachunki:"))
        .skip(1)
        .take_while(|w| !to_pusty(&w.pola))
        .flat_map(|w| w.pola.iter().filter_map(|p| numer_rachunku(p)))
        .collect()
}

/// 26 cyfr numeru rachunku bez spacji, apostrofów i „PL”; `None`, gdy to nie numer rachunku.
fn numer_rachunku(tekst: &str) -> Option<String> {
    let bez_ozdobnikow: String = tekst
        .trim_matches(|z: char| z == '\'' || z.is_whitespace())
        .trim_start_matches("PL")
        .chars()
        .filter(|z| !z.is_whitespace())
        .collect();
    (bez_ozdobnikow.len() == 26 && bez_ozdobnikow.chars().all(|z| z.is_ascii_digit()))
        .then_some(bez_ozdobnikow)
}

/// Okres z linijki `"Zakres dat:";"RRRR-MM-DD - RRRR-MM-DD"`.
fn zakres_dat(naglowek: &[WierszCsv]) -> Option<(Data, Data)> {
    let wiersz = naglowek
        .iter()
        .find(|w| w.pola.first().map(|p| p.trim()) == Some("Zakres dat:"))?;
    let (od, do_) = wiersz.pola.get(1)?.split_once(" - ")?;
    Some((data_z_tekstu(od.trim())?, data_z_tekstu(do_.trim())?))
}

/// Data w postaci „RRRR-MM-DD”.
fn data_z_tekstu(tekst: &str) -> Option<Data> {
    let czesci: Vec<&str> = tekst.split('-').collect();
    let [rok, miesiac, dzien] = czesci.as_slice() else {
        return None;
    };
    if rok.len() != 4 || miesiac.len() != 2 || dzien.len() != 2 {
        return None;
    }
    let tylko_cyfry = |t: &str| t.chars().all(|z| z.is_ascii_digit());
    if !(tylko_cyfry(rok) && tylko_cyfry(miesiac) && tylko_cyfry(dzien)) {
        return None;
    }
    let (rok, miesiac, dzien): (i32, u32, u32) = (
        rok.parse().ok()?,
        miesiac.parse().ok()?,
        dzien.parse().ok()?,
    );
    let poprawna =
        (1..=12).contains(&miesiac) && (1..=dni_w_miesiacu(rok, miesiac)).contains(&dzien);
    poprawna.then(|| Data::new(rok, miesiac, dzien))
}

/// Kwota z przecinkiem dziesiętnym („-1 234,5” → -123450); spacje między cyframi pomija.
fn kwota_w_groszach(tekst: &str) -> Option<i64> {
    let bez_spacji: String = tekst.chars().filter(|z| !z.is_whitespace()).collect();
    let (znak, liczba) = match bez_spacji.strip_prefix('-') {
        Some(reszta) => (-1, reszta),
        None => (1, bez_spacji.strip_prefix('+').unwrap_or(&bez_spacji)),
    };
    let (zlote, grosze) = match liczba.split_once(',') {
        Some((zlote, grosze)) if !grosze.is_empty() && grosze.len() <= 2 => (zlote, grosze),
        Some(_) => return None,
        None => (liczba, "0"),
    };
    let tylko_cyfry = |t: &str| !t.is_empty() && t.chars().all(|z| z.is_ascii_digit());
    if !tylko_cyfry(zlote) || !tylko_cyfry(grosze) {
        return None;
    }
    let grosze: i64 = format!("{grosze:0<2}").parse().ok()?;
    let zlote: i64 = zlote.parse().ok()?;
    Some(znak * zlote.checked_mul(100)?.checked_add(grosze)?)
}

fn zwin_spacje(tekst: &str) -> String {
    tekst.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Wiersz CSV z numerem linijki pliku (od 1), w której się zaczyna.
struct WierszCsv {
    numer: usize,
    pola: Vec<String>,
}

/// Dzieli tekst na wiersze i pola: separator `;`, pole w cudzysłowach może zawierać `;`,
/// znak nowej linii i podwojony cudzysłów (`""` → `"`).
fn podziel_csv(tekst: &str) -> Vec<WierszCsv> {
    let mut wiersze = Vec::new();
    let mut pola = Vec::new();
    let mut pole = String::new();
    let mut w_cudzyslowie = false;
    let mut linijka = 1;
    let mut poczatek_wiersza = 1;
    let mut znaki = tekst.chars().peekable();
    while let Some(znak) = znaki.next() {
        if w_cudzyslowie {
            match znak {
                '"' if znaki.peek() == Some(&'"') => {
                    znaki.next();
                    pole.push('"');
                }
                '"' => w_cudzyslowie = false,
                '\n' => {
                    linijka += 1;
                    pole.push('\n');
                }
                _ => pole.push(znak),
            }
            continue;
        }
        match znak {
            '"' if pole.is_empty() => w_cudzyslowie = true,
            ';' => pola.push(std::mem::take(&mut pole)),
            '\r' => {}
            '\n' => {
                pola.push(std::mem::take(&mut pole));
                wiersze.push(WierszCsv {
                    numer: poczatek_wiersza,
                    pola: std::mem::take(&mut pola),
                });
                linijka += 1;
                poczatek_wiersza = linijka;
            }
            _ => pole.push(znak),
        }
    }
    if !pole.is_empty() || !pola.is_empty() {
        pola.push(pole);
        wiersze.push(WierszCsv {
            numer: poczatek_wiersza,
            pola,
        });
    }
    wiersze
}

/// Tekst pliku: poprawny UTF-8 (bez znacznika BOM) przyjmuje wprost, inaczej czyta jako Windows-1250.
fn dekoduj(bajty: &[u8]) -> String {
    let bajty = bajty.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bajty);
    if let Ok(tekst) = std::str::from_utf8(bajty) {
        return tekst.to_string();
    }
    bajty
        .iter()
        .map(|&b| match b {
            0x00..=0x7F => char::from(b),
            _ => WINDOWS_1250[usize::from(b - 0x80)],
        })
        .collect()
}

/// Znaki Windows-1250 dla bajtów 0x80–0xFF; bajty bez znaku → U+FFFD.
const WINDOWS_1250: [char; 128] = [
    '\u{20AC}', '\u{FFFD}', '\u{201A}', '\u{FFFD}', '\u{201E}', '\u{2026}', '\u{2020}',
    '\u{2021}', // 0x80
    '\u{FFFD}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{015A}', '\u{0164}', '\u{017D}',
    '\u{0179}', // 0x88
    '\u{FFFD}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}',
    '\u{2014}', // 0x90
    '\u{FFFD}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{015B}', '\u{0165}', '\u{017E}',
    '\u{017A}', // 0x98
    '\u{00A0}', '\u{02C7}', '\u{02D8}', '\u{0141}', '\u{00A4}', '\u{0104}', '\u{00A6}',
    '\u{00A7}', // 0xA0
    '\u{00A8}', '\u{00A9}', '\u{015E}', '\u{00AB}', '\u{00AC}', '\u{00AD}', '\u{00AE}',
    '\u{017B}', // 0xA8
    '\u{00B0}', '\u{00B1}', '\u{02DB}', '\u{0142}', '\u{00B4}', '\u{00B5}', '\u{00B6}',
    '\u{00B7}', // 0xB0
    '\u{00B8}', '\u{0105}', '\u{015F}', '\u{00BB}', '\u{013D}', '\u{02DD}', '\u{013E}',
    '\u{017C}', // 0xB8
    '\u{0154}', '\u{00C1}', '\u{00C2}', '\u{0102}', '\u{00C4}', '\u{0139}', '\u{0106}',
    '\u{00C7}', // 0xC0
    '\u{010C}', '\u{00C9}', '\u{0118}', '\u{00CB}', '\u{011A}', '\u{00CD}', '\u{00CE}',
    '\u{010E}', // 0xC8
    '\u{0110}', '\u{0143}', '\u{0147}', '\u{00D3}', '\u{00D4}', '\u{0150}', '\u{00D6}',
    '\u{00D7}', // 0xD0
    '\u{0158}', '\u{016E}', '\u{00DA}', '\u{0170}', '\u{00DC}', '\u{00DD}', '\u{0162}',
    '\u{00DF}', // 0xD8
    '\u{0155}', '\u{00E1}', '\u{00E2}', '\u{0103}', '\u{00E4}', '\u{013A}', '\u{0107}',
    '\u{00E7}', // 0xE0
    '\u{010D}', '\u{00E9}', '\u{0119}', '\u{00EB}', '\u{011B}', '\u{00ED}', '\u{00EE}',
    '\u{010F}', // 0xE8
    '\u{0111}', '\u{0144}', '\u{0148}', '\u{00F3}', '\u{00F4}', '\u{0151}', '\u{00F6}',
    '\u{00F7}', // 0xF0
    '\u{0159}', '\u{016F}', '\u{00FA}', '\u{0171}', '\u{00FC}', '\u{00FD}', '\u{0163}',
    '\u{02D9}', // 0xF8
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Data;
    use crate::wyciag::{Bank, Transakcja};

    fn odczytany(bajty: &[u8]) -> OdczytanyWyciag {
        odczytaj(bajty)
            .expect("plik ING powinien zostać rozpoznany")
            .expect("plik powinien się odczytać")
    }

    fn zamien(bajty: &[u8], co: &[u8], na: &[u8]) -> Vec<u8> {
        let poz = bajty
            .windows(co.len())
            .position(|okno| okno == co)
            .expect("fragment do zamiany jest w przykładzie");
        [&bajty[..poz], na, &bajty[poz + co.len()..]].concat()
    }

    #[test]
    fn przyklad_daje_wszystkie_transakcje_w_kolejnosci_pliku_i_okres_z_naglowka() {
        let przyklad = przyklad_albo_pomin!("ing.csv");
        let wyciag = odczytany(&przyklad);
        assert_eq!(wyciag.bank, Bank::Ing);
        assert_eq!(wyciag.od, Data::new(2026, 11, 1));
        assert_eq!(wyciag.do_, Data::new(2026, 11, 30));
        let daty: Vec<Data> = wyciag.transakcje.iter().map(|t| t.data).collect();
        assert_eq!(
            daty,
            vec![
                Data::new(2026, 11, 27),
                Data::new(2026, 11, 25),
                Data::new(2026, 11, 10),
                Data::new(2026, 11, 12),
                Data::new(2026, 11, 12),
                Data::new(2026, 11, 30),
                Data::new(2026, 11, 15),
                Data::new(2026, 11, 28),
            ]
        );
    }

    #[test]
    fn zwykla_platnosc_blik_z_polskimi_literami() {
        let przyklad = przyklad_albo_pomin!("ing.csv");
        let wyciag = odczytany(&przyklad);
        assert_eq!(
            wyciag.transakcje[1],
            Transakcja {
                numer: Some("202611250000000001".to_string()),
                data: Data::new(2026, 11, 25),
                kwota_gr: -2345,
                waluta: "PLN".to_string(),
                kontrahent: "ŻABKA Z1234 K.1 ŁÓDŹ".to_string(),
                tytul: "Płatność BLIK 25.11.2026 Nr transakcji 11111111111 www.zabka.pl"
                    .to_string(),
                konto: "Konto Jana".to_string(),
                zaksiegowana: true,
                wlasny_przelew: false,
            }
        );
    }

    #[test]
    fn wplyw_z_cudzyslowem_i_srednikiem_w_nazwie_kontrahenta() {
        let przyklad = przyklad_albo_pomin!("ing.csv");
        let wplyw = &odczytany(&przyklad).transakcje[2];
        assert_eq!(wplyw.kwota_gr, 500_000);
        assert_eq!(
            wplyw.kontrahent,
            "FIRMA \"KRZAK\" SP. Z O.O.;ODDZIAŁ PÓŁNOC"
        );
        assert_eq!(wplyw.tytul, "Wynagrodzenie za październik");
        assert_eq!(wplyw.numer.as_deref(), Some("202611100000000002"));
        assert!(wplyw.zaksiegowana);
        assert!(!wplyw.wlasny_przelew);
    }

    #[test]
    fn transakcja_w_toku_bierze_kwote_z_blokady() {
        let przyklad = przyklad_albo_pomin!("ing.csv");
        let w_toku = &odczytany(&przyklad).transakcje[7];
        assert_eq!(
            *w_toku,
            Transakcja {
                numer: None,
                data: Data::new(2026, 11, 28),
                kwota_gr: -8710,
                waluta: "PLN".to_string(),
                kontrahent: "LIDL SKLEP 123".to_string(),
                tytul: "Płatność kartą 27.11.2026 Nr karty 1111xx0000".to_string(),
                konto: "Konto Jana".to_string(),
                zaksiegowana: false,
                wlasny_przelew: false,
            }
        );
    }

    /// Eksport jednego rachunku bez ukrytego salda: zamiast „Konto” są kolumny
    /// „Saldo po transakcji” i „Waluta”.

    #[test]
    fn uklad_z_saldem_bez_kolumny_konto_daje_te_same_transakcje() {
        let z_saldem = przyklad_albo_pomin!("ing-z-saldem.csv");
        let wyciag = odczytany(&z_saldem);
        assert_eq!(wyciag.bank, Bank::Ing);
        assert_eq!(wyciag.od, Data::new(2026, 11, 1));
        assert_eq!(wyciag.do_, Data::new(2026, 11, 30));
        let kwoty: Vec<i64> = wyciag.transakcje.iter().map(|t| t.kwota_gr).collect();
        assert_eq!(kwoty, vec![-4500, -10000, 300000, -90000]);
        assert_eq!(
            wyciag.transakcje[0],
            Transakcja {
                numer: None,
                data: Data::new(2026, 11, 29),
                kwota_gr: -4500,
                waluta: "PLN".to_string(),
                kontrahent: "BIEDRONKA 1234 PRZYKŁADOWO".to_string(),
                tytul: "Płatność kartą 28.11.2026 Nr karty 1111xx0000".to_string(),
                konto: String::new(),
                zaksiegowana: false,
                wlasny_przelew: false,
            }
        );
        assert_eq!(
            wyciag.transakcje[1],
            Transakcja {
                numer: Some("202611270000000011".to_string()),
                data: Data::new(2026, 11, 27),
                kwota_gr: -10000,
                waluta: "PLN".to_string(),
                kontrahent: "SKLEP \"U JANA\"".to_string(),
                tytul: "Płatność BLIK 27.11.2026 Nr transakcji 22222222222".to_string(),
                konto: String::new(),
                zaksiegowana: true,
                wlasny_przelew: false,
            }
        );
    }

    #[test]
    fn doladowanie_revoluta_karta_i_przelewem_to_przelew_wlasny() {
        let przyklad = przyklad_albo_pomin!("ing.csv");
        let transakcje = odczytany(&przyklad).transakcje;
        let karta = &transakcje[0];
        assert_eq!(karta.kontrahent, "Revolut**1234* Dublin IE");
        assert_eq!(karta.kwota_gr, -15_000);
        assert!(!karta.zaksiegowana);
        assert!(karta.wlasny_przelew);
        let przelew = &transakcje[6];
        assert_eq!(przelew.kwota_gr, -20_000);
        assert!(przelew.wlasny_przelew);
    }

    #[test]
    fn przelew_miedzy_rachunkami_z_naglowka_widac_na_obu_kontach_jako_wlasny() {
        let przyklad = przyklad_albo_pomin!("ing.csv");
        let transakcje = odczytany(&przyklad).transakcje;
        let z_osobistego = &transakcje[3];
        assert_eq!(z_osobistego.konto, "Konto Jana");
        assert_eq!(z_osobistego.kwota_gr, -100_000);
        assert!(z_osobistego.wlasny_przelew);
        let na_oszczednosciowym = &transakcje[4];
        assert_eq!(na_oszczednosciowym.konto, "Oszczędności");
        assert_eq!(na_oszczednosciowym.kwota_gr, 100_000);
        assert!(na_oszczednosciowym.wlasny_przelew);
    }

    #[test]
    fn odsetki_na_oszczednosciowym_to_nie_przelew_wlasny() {
        let przyklad = przyklad_albo_pomin!("ing.csv");
        let odsetki = &odczytany(&przyklad).transakcje[5];
        assert_eq!(odsetki.konto, "Oszczędności");
        assert_eq!(odsetki.tytul, "Kap.odsetek od lokat");
        assert_eq!(odsetki.kwota_gr, 321);
        assert!(!odsetki.wlasny_przelew);
    }

    #[test]
    fn plik_innego_banku_albo_pusty_nie_jest_rozpoznany() {
        let revolut = b"Type,Product,Started Date,Completed Date,Description,Amount,Fee,Currency,State,Balance\nCARD_PAYMENT,Current,2026-11-20 10:00:00,2026-11-21 10:00:00,Shop,-1.00,0.00,PLN,COMPLETED,10.00\n";
        assert_eq!(odczytaj(revolut), None);
        assert_eq!(odczytaj(b""), None);
        assert_eq!(odczytaj(&[0xFF, 0x00, 0x9C, 0x3B, 0x22]), None);
    }

    #[test]
    fn bledna_kwota_wskazuje_numer_linijki() {
        let przyklad = przyklad_albo_pomin!("ing.csv");
        let zepsuty = zamien(&przyklad, b"-23,45", b"-23,4x");
        assert_eq!(
            odczytaj(&zepsuty),
            Some(Err(BladWyciagu::BlednyWiersz { numer: 22 }))
        );
    }

    #[test]
    fn bledna_data_wskazuje_numer_linijki() {
        let przyklad = przyklad_albo_pomin!("ing.csv");
        let zepsuty = zamien(&przyklad, b"2026-11-28;;", b"2026-13-28;;");
        assert_eq!(
            odczytaj(&zepsuty),
            Some(Err(BladWyciagu::BlednyWiersz { numer: 28 }))
        );
    }

    #[test]
    fn uciety_wiersz_bez_kwoty_jest_bledny() {
        let przyklad = przyklad_albo_pomin!("ing.csv");
        let zepsuty = zamien(
            &przyklad,
            b"\" Na wakacje\";'11111122223333444455556666 ';", // prywatne-ok: zmyślony numer
            b"\" Na wakacje\"\n",
        );
        assert_eq!(
            odczytaj(&zepsuty),
            Some(Err(BladWyciagu::BlednyWiersz { numer: 25 }))
        );
    }

    #[test]
    fn plik_w_utf8_bez_zakresu_dat_bierze_okres_z_transakcji() {
        let tekst = "\"Lista transakcji\";;;;;\"ING Bank Śląski S.A.\";\n\
            \n\
            \"Data transakcji\";\"Data księgowania\";\"Dane kontrahenta\";\"Tytuł\";\"Nr rachunku\";\"Nazwa banku\";\"Szczegóły\";\"Nr transakcji\";\"Kwota transakcji (waluta rachunku)\";\"Waluta\";\"Kwota blokady/zwolnienie blokady\";\"Waluta\";\"Kwota płatności w walucie\";\"Waluta\";\"Konto\";\n\
            2026-10-05;2026-10-06;\" Piekarnia Źdźbło \";\" Chleb \";;;\"TR.KART  \";'7';-4,5;PLN;;;;;\"Konto\";\n\
            2026-09-30;2026-10-01;\" Kiosk \";\" Gazeta \";;;\"TR.KART  \";'8';-3,00;PLN;;;;;\"Konto\";\n";
        let wyciag = odczytany(tekst.as_bytes());
        assert_eq!(wyciag.od, Data::new(2026, 9, 30));
        assert_eq!(wyciag.do_, Data::new(2026, 10, 5));
        assert_eq!(wyciag.transakcje[0].kontrahent, "Piekarnia Źdźbło");
        assert_eq!(wyciag.transakcje[0].kwota_gr, -450);
        assert_eq!(wyciag.transakcje[1].numer.as_deref(), Some("8"));
    }

    #[test]
    fn rozpoznany_plik_bez_transakcji_jest_pusty() {
        let tekst = "\"Lista transakcji\";;;;;\"ING Bank Śląski S.A.\";\n\
            \"Data transakcji\";\"Data księgowania\";\"Dane kontrahenta\";\"Tytuł\";\"Nr rachunku\";\"Nazwa banku\";\"Szczegóły\";\"Nr transakcji\";\"Kwota transakcji (waluta rachunku)\";\"Waluta\";\"Kwota blokady/zwolnienie blokady\";\"Waluta\";\"Kwota płatności w walucie\";\"Waluta\";\"Konto\";\n\
            \n\
            \"Dokument ma charakter informacyjny, nie stanowi dowodu księgowego\";\n";
        assert_eq!(odczytaj(tekst.as_bytes()), Some(Err(BladWyciagu::Pusty)));
    }

    #[test]
    fn dekodowanie_polskich_liter_z_windows_1250() {
        let bajty = [
            0xA5, 0xB9, 0xC6, 0xE6, 0xCA, 0xEA, 0xA3, 0xB3, 0xD1, 0xF1, 0xD3, 0xF3, 0x8C, 0x9C,
            0x8F, 0x9F, 0xAF, 0xBF, b'!',
        ];
        assert_eq!(dekoduj(&bajty), "ĄąĆćĘęŁłŃńÓóŚśŹźŻż!");
    }
}
