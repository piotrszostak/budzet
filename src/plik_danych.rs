//! Format pliku z danymi urządzenia: czytelny tekst, jedna linijka na zmianę.
//!
//! ```text
//! budzet 1
//! wpis a7f3 2026-11-28 -39 "biedra" "Jedzenie" @2026-11-28T14:03:05.120Z
//! wpis b2c1 2026-11-28 +6000 "wypłata" "Wpływy" "przelew od firmy" @2026-11-28T14:04:00.000Z
//! usun a7f3 @2026-11-28T15:00:00.000Z
//! limit 2026-11 "Jedzenie" 1000 @2026-11-28T14:05:00.000Z
//! kategoria "biedra" "Jedzenie" @2026-11-28T14:06:00.000Z
//! ```
//!
//! Wersja 2 dokłada wczytane wyciągi z banku, zapamiętane nazwy z banku i znacznik
//! wyciągu przy wpisie (nagłówek `budzet 2` dostaje dopiero plik, który ich używa):
//!
//! ```text
//! budzet 2
//! wyciag ing-2026-11 ING 2026-11-01 2026-11-28 "Lista_transakcji.csv" 42 @2026-11-28T16:00:00.000Z
//! wpis w1 2026-11-27 -40 "Żabka" "Jedzenie" "ŻABKA Z1234 39,99 PLN" wyciag=ing-2026-11 @2026-11-28T16:00:00.000Z
//! nazwa-z-banku "ŻABKA Z1234 K.1 WROCŁAW" "Żabka" @2026-11-28T16:00:01.000Z
//! ```
//!
//! Wersja 3 dokłada pary możliwych dubli oznaczone „Różne” (ręczny wpis, wpis z wyciągu)
//! i cofnięcie takiego oznaczenia:
//!
//! ```text
//! budzet 3
//! rozne a7f3 w1 @2026-11-28T16:05:00.000Z
//! rozne a7f3 w1 cofniete @2026-11-28T16:06:00.000Z
//! ```
//!
//! Wersja 4 dokłada własne kategorie: opis (id, nazwa, ikona, kolor), usunięcie
//! z kategorią, do której przechodzą wpisy, i kolejność. Wpisy, limity i poprawki
//! trzymają id kategorii – dla gotowej to jej pierwotna nazwa:
//!
//! ```text
//! budzet 4
//! kategoria-opis "Zwierzęta" "Zwierzęta" paw-print turkus @2026-11-28T14:00:00.000Z
//! kategoria-opis "Kawiarnie" "Kawa" coffee pomar @2026-11-28T14:01:00.000Z
//! kategoria-usunieta "Rozrywka" "Bez kategorii" @2026-11-28T14:02:00.000Z
//! kolejnosc-kategorii "Zwierzęta" "Jedzenie" @2026-11-28T14:04:00.000Z
//! ```
//!
//! Każda linijka kończy się czasem zmiany (UTC), po którym przy łączeniu plików
//! z kilku urządzeń wygrywa późniejsza zmiana. Puste linijki i `#` są pomijane.

use crate::data::{Data, dni_w_miesiacu};
use crate::szybki_wpis::Wpis;
use crate::wyciag::Bank;
use crate::zestaw_kategorii::OpisKategorii;

/// Najnowsza wersja formatu, którą aplikacja umie czytać i zapisywać.
pub const WERSJA: u32 = 4;

/// Wersja zapisywana w nowym pliku, dopóki nie ma w nim linijek z nowszej wersji.
pub const WERSJA_PODSTAWOWA: u32 = 1;

const ZNACZNIK_WYCIAGU: &str = "wyciag=";

const ZNACZNIK_COFNIECIA: &str = "cofniete";

const BANKI: [Bank; 2] = [Bank::Ing, Bank::Revolut];

/// Chwila w milisekundach od 1970-01-01 UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Czas(pub i64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Zmiana {
    /// Nowy albo zmieniony wpis (ten sam `id` = ta sama pozycja na liście).
    Wpis {
        id: String,
        wpis: Wpis,
        notatka: Option<String>,
        /// Id wyciągu, z którego wpis pochodzi (wersja 2).
        wyciag: Option<String>,
        czas: Czas,
    },
    Usuniecie {
        id: String,
        czas: Czas,
    },
    /// Limit od danego miesiąca w górę; kwota 0 = bez limitu.
    Limit {
        rok: i32,
        miesiac: u32,
        kategoria: String,
        kwota_zl: i64,
        czas: Czas,
    },
    /// Kategoria poprawiona przez użytkownika dla nazwy wpisu.
    PoprawkaKategorii {
        nazwa: String,
        kategoria: String,
        czas: Czas,
    },
    /// Wczytany wyciąg z banku (wersja 2).
    Wyciag {
        wyciag: WczytanyWyciag,
        czas: Czas,
    },
    /// Nazwa poprawiona przez użytkownika dla surowej nazwy z banku (wersja 2).
    NazwaZBanku {
        surowa: String,
        nazwa: String,
        czas: Czas,
    },
    /// Para możliwych dubli oznaczona „Różne” albo cofnięcie tego (wersja 3).
    Rozne {
        reczny: String,
        z_wyciagu: String,
        cofniete: bool,
        czas: Czas,
    },
    /// Nowa albo zmieniona kategoria; przywraca usuniętą (wersja 4).
    OpisKategorii {
        opis: OpisKategorii,
        czas: Czas,
    },
    /// Usunięta kategoria; jej wpisy przechodzą do `cel` (wersja 4).
    UsunietaKategoria {
        id: String,
        cel: String,
        czas: Czas,
    },
    /// Kolejność kategorii ustawiona przez użytkownika (wersja 4).
    KolejnoscKategorii {
        ids: Vec<String>,
        czas: Czas,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WczytanyWyciag {
    /// Bez spacji; ten sam wyciąg wczytany na dwóch urządzeniach ma to samo id.
    pub id: String,
    pub bank: Bank,
    /// Okres wyciągu, obie daty włącznie.
    pub pierwszy_dzien: Data,
    pub ostatni_dzien: Data,
    /// Nazwa wczytanego pliku.
    pub plik: String,
    pub liczba_wpisow: usize,
}

/// Linijka pliku, której nie dało się odczytać (numer od 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlednaLinijka {
    pub numer: usize,
    pub tresc: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BladPliku {
    BrakNaglowka,
    /// Plik z nowszej wersji aplikacji – nie czytamy, żeby niczego nie przekręcić.
    NowszaWersja(u32),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OdczytanyPlik {
    pub zmiany: Vec<Zmiana>,
    pub bledne: Vec<BlednaLinijka>,
}

pub fn naglowek(wersja: u32) -> String {
    format!("budzet {wersja}")
}

/// Wersja z pierwszej linijki („budzet 2” → 2); `None`, gdy to nie nagłówek budżetu.
pub fn wersja_naglowka(tekst: &str) -> Option<u32> {
    tekst
        .lines()
        .next()?
        .trim()
        .strip_prefix("budzet ")?
        .trim()
        .parse()
        .ok()
}

/// Czy tekst wygląda na plik budżetu (nagłówek albo choć jedna linijka zmiany),
/// a nie na cudzą notatkę leżącą w folderze.
pub fn wyglada_na_plik_budzetu(tekst: &str) -> bool {
    wersja_naglowka(tekst).is_some()
        || tekst
            .lines()
            .any(|tresc| odczytaj_linijke(tresc.trim()).is_some())
}

/// Najniższa wersja formatu, w której da się zapisać te zmiany.
pub fn wymagana_wersja(zmiany: &[Zmiana]) -> u32 {
    zmiany
        .iter()
        .map(|zmiana| match zmiana {
            Zmiana::Wpis {
                wyciag: Some(_), ..
            }
            | Zmiana::Wyciag { .. }
            | Zmiana::NazwaZBanku { .. } => 2,
            Zmiana::Rozne { .. } => 3,
            Zmiana::OpisKategorii { .. }
            | Zmiana::UsunietaKategoria { .. }
            | Zmiana::KolejnoscKategorii { .. } => 4,
            Zmiana::Wpis { wyciag: None, .. }
            | Zmiana::Usuniecie { .. }
            | Zmiana::Limit { .. }
            | Zmiana::PoprawkaKategorii { .. } => WERSJA_PODSTAWOWA,
        })
        .max()
        .unwrap_or(WERSJA_PODSTAWOWA)
}

pub fn linijka(zmiana: &Zmiana) -> String {
    match zmiana {
        Zmiana::Wpis {
            id,
            wpis,
            notatka,
            wyciag,
            czas,
        } => {
            let mut tekst = format!(
                "wpis {id} {} {:+} {} {}",
                data_tekst(wpis.data),
                wpis.kwota_zl,
                w_cudzyslowie(&wpis.nazwa),
                w_cudzyslowie(&wpis.kategoria),
            );
            if let Some(notatka) = notatka {
                tekst.push(' ');
                tekst.push_str(&w_cudzyslowie(notatka));
            }
            if let Some(wyciag) = wyciag {
                tekst.push_str(&format!(" {ZNACZNIK_WYCIAGU}{wyciag}"));
            }
            format!("{tekst} @{}", czas.tekst())
        }
        Zmiana::Usuniecie { id, czas } => format!("usun {id} @{}", czas.tekst()),
        Zmiana::Limit {
            rok,
            miesiac,
            kategoria,
            kwota_zl,
            czas,
        } => format!(
            "limit {rok:04}-{miesiac:02} {} {kwota_zl} @{}",
            w_cudzyslowie(kategoria),
            czas.tekst()
        ),
        Zmiana::PoprawkaKategorii {
            nazwa,
            kategoria,
            czas,
        } => format!(
            "kategoria {} {} @{}",
            w_cudzyslowie(nazwa),
            w_cudzyslowie(kategoria),
            czas.tekst()
        ),
        Zmiana::Wyciag { wyciag, czas } => format!(
            "wyciag {} {} {} {} {} {} @{}",
            wyciag.id,
            wyciag.bank.nazwa(),
            data_tekst(wyciag.pierwszy_dzien),
            data_tekst(wyciag.ostatni_dzien),
            w_cudzyslowie(&wyciag.plik),
            wyciag.liczba_wpisow,
            czas.tekst()
        ),
        Zmiana::NazwaZBanku {
            surowa,
            nazwa,
            czas,
        } => format!(
            "nazwa-z-banku {} {} @{}",
            w_cudzyslowie(surowa),
            w_cudzyslowie(nazwa),
            czas.tekst()
        ),
        Zmiana::Rozne {
            reczny,
            z_wyciagu,
            cofniete,
            czas,
        } => {
            let cofniecie = match cofniete {
                true => format!(" {ZNACZNIK_COFNIECIA}"),
                false => String::new(),
            };
            format!("rozne {reczny} {z_wyciagu}{cofniecie} @{}", czas.tekst())
        }
        Zmiana::OpisKategorii { opis, czas } => format!(
            "kategoria-opis {} {} {} {} @{}",
            w_cudzyslowie(&opis.id),
            w_cudzyslowie(&opis.nazwa),
            opis.ikona,
            opis.kolor,
            czas.tekst()
        ),
        Zmiana::UsunietaKategoria { id, cel, czas } => format!(
            "kategoria-usunieta {} {} @{}",
            w_cudzyslowie(id),
            w_cudzyslowie(cel),
            czas.tekst()
        ),
        Zmiana::KolejnoscKategorii { ids, czas } => {
            let mut tekst = "kolejnosc-kategorii".to_string();
            for id in ids {
                tekst.push(' ');
                tekst.push_str(&w_cudzyslowie(id));
            }
            format!("{tekst} @{}", czas.tekst())
        }
    }
}

pub fn odczytaj(tekst: &str) -> Result<OdczytanyPlik, BladPliku> {
    let wersja = wersja_naglowka(tekst).ok_or(BladPliku::BrakNaglowka)?;
    if wersja > WERSJA {
        return Err(BladPliku::NowszaWersja(wersja));
    }
    let mut odczyt = OdczytanyPlik::default();
    for (indeks, tresc) in tekst.lines().enumerate().skip(1) {
        let tresc = tresc.trim();
        if tresc.is_empty() || tresc.starts_with('#') {
            continue;
        }
        // Linijka z nowszej wersji niż nagłówek pliku jest błędna jak każda inna nieznana.
        match odczytaj_linijke(tresc)
            .filter(|zmiana| wymagana_wersja(std::slice::from_ref(zmiana)) <= wersja)
        {
            Some(zmiana) => odczyt.zmiany.push(zmiana),
            None => odczyt.bledne.push(BlednaLinijka {
                numer: indeks + 1,
                tresc: tresc.to_string(),
            }),
        }
    }
    Ok(odczyt)
}

/// Słowo bez spacji albo tekst w cudzysłowie (z `\"`, `\\`, `\n`).
#[derive(Debug, PartialEq)]
enum Pole {
    Slowo(String),
    Tekst(String),
}

fn odczytaj_linijke(tresc: &str) -> Option<Zmiana> {
    let mut pola = podziel_na_pola(tresc)?;
    let czas = match pola.pop()? {
        Pole::Slowo(slowo) => Czas::z_tekstu(slowo.strip_prefix('@')?)?,
        Pole::Tekst(_) => return None,
    };
    let mut pola = pola.into_iter();
    let rodzaj = slowo(pola.next()?)?;
    let zmiana = match rodzaj.as_str() {
        "wpis" => {
            let id = slowo(pola.next()?)?;
            let data = data_z_tekstu(&slowo(pola.next()?)?)?;
            let kwota_zl = kwota_ze_znakiem(&slowo(pola.next()?)?)?;
            let nazwa = tekst(pola.next()?)?;
            let kategoria = tekst(pola.next()?)?;
            let mut pola = pola.by_ref().peekable();
            let notatka = match pola.next_if(|pole| matches!(pole, Pole::Tekst(_))) {
                Some(pole) => Some(tekst(pole)?),
                None => None,
            };
            let wyciag = match pola.next() {
                Some(pole) => Some(znacznik_wyciagu(pole)?),
                None => None,
            };
            if pola.next().is_some() {
                return None;
            }
            Zmiana::Wpis {
                id,
                wpis: Wpis {
                    kwota_zl,
                    nazwa,
                    kategoria,
                    data,
                },
                notatka,
                wyciag,
                czas,
            }
        }
        "usun" => Zmiana::Usuniecie {
            id: slowo(pola.next()?)?,
            czas,
        },
        "limit" => {
            let (rok, miesiac) = miesiac_z_tekstu(&slowo(pola.next()?)?)?;
            let kategoria = tekst(pola.next()?)?;
            let kwota = slowo(pola.next()?)?;
            if !kwota.bytes().all(|znak| znak.is_ascii_digit()) {
                return None;
            }
            Zmiana::Limit {
                rok,
                miesiac,
                kategoria,
                kwota_zl: kwota.parse().ok()?,
                czas,
            }
        }
        "kategoria" => Zmiana::PoprawkaKategorii {
            nazwa: tekst(pola.next()?)?,
            kategoria: tekst(pola.next()?)?,
            czas,
        },
        "wyciag" => {
            let id = slowo(pola.next()?)?;
            let bank = slowo(pola.next()?)?;
            let bank = BANKI.into_iter().find(|znany| znany.nazwa() == bank)?;
            let pierwszy_dzien = data_z_tekstu(&slowo(pola.next()?)?)?;
            let ostatni_dzien = data_z_tekstu(&slowo(pola.next()?)?)?;
            let plik = tekst(pola.next()?)?;
            let liczba_wpisow = slowo(pola.next()?)?;
            if !liczba_wpisow.bytes().all(|znak| znak.is_ascii_digit()) {
                return None;
            }
            Zmiana::Wyciag {
                wyciag: WczytanyWyciag {
                    id,
                    bank,
                    pierwszy_dzien,
                    ostatni_dzien,
                    plik,
                    liczba_wpisow: liczba_wpisow.parse().ok()?,
                },
                czas,
            }
        }
        "rozne" => {
            let reczny = slowo(pola.next()?)?;
            let z_wyciagu = slowo(pola.next()?)?;
            let cofniete = match pola.next() {
                None => false,
                Some(pole) => {
                    if slowo(pole)? != ZNACZNIK_COFNIECIA {
                        return None;
                    }
                    true
                }
            };
            Zmiana::Rozne {
                reczny,
                z_wyciagu,
                cofniete,
                czas,
            }
        }
        "kategoria-opis" => Zmiana::OpisKategorii {
            opis: OpisKategorii {
                id: niepusty_tekst(pola.next()?)?,
                nazwa: niepusty_tekst(pola.next()?)?,
                ikona: nazwa_wygladu(pola.next()?)?,
                kolor: nazwa_wygladu(pola.next()?)?,
            },
            czas,
        },
        "kategoria-usunieta" => Zmiana::UsunietaKategoria {
            id: niepusty_tekst(pola.next()?)?,
            cel: niepusty_tekst(pola.next()?)?,
            czas,
        },
        "kolejnosc-kategorii" => Zmiana::KolejnoscKategorii {
            ids: pola.by_ref().map(niepusty_tekst).collect::<Option<_>>()?,
            czas,
        },
        "nazwa-z-banku" => Zmiana::NazwaZBanku {
            surowa: tekst(pola.next()?)?,
            nazwa: tekst(pola.next()?)?,
            czas,
        },
        _ => return None,
    };
    if pola.next().is_some() {
        return None;
    }
    Some(zmiana)
}

/// `wyciag=<id>` z niepustym id.
fn znacznik_wyciagu(pole: Pole) -> Option<String> {
    let id = slowo(pole)?.strip_prefix(ZNACZNIK_WYCIAGU)?.to_string();
    (!id.is_empty()).then_some(id)
}

fn niepusty_tekst(pole: Pole) -> Option<String> {
    tekst(pole).filter(|tekst| !tekst.is_empty())
}

/// Nazwa ikony albo koloru: małe litery, cyfry i myślniki, np. „paw-print”.
fn nazwa_wygladu(pole: Pole) -> Option<String> {
    slowo(pole).filter(|slowo| {
        !slowo.is_empty()
            && slowo
                .bytes()
                .all(|znak| znak.is_ascii_lowercase() || znak.is_ascii_digit() || znak == b'-')
    })
}

fn slowo(pole: Pole) -> Option<String> {
    match pole {
        Pole::Slowo(slowo) => Some(slowo),
        Pole::Tekst(_) => None,
    }
}

fn tekst(pole: Pole) -> Option<String> {
    match pole {
        Pole::Tekst(tekst) => Some(tekst),
        Pole::Slowo(_) => None,
    }
}

fn podziel_na_pola(tresc: &str) -> Option<Vec<Pole>> {
    let mut pola = Vec::new();
    let mut znaki = tresc.chars().peekable();
    while let Some(&znak) = znaki.peek() {
        if znak == ' ' {
            znaki.next();
        } else if znak == '"' {
            znaki.next();
            let mut tekst = String::new();
            loop {
                match znaki.next()? {
                    '"' => break,
                    '\\' => match znaki.next()? {
                        '"' => tekst.push('"'),
                        '\\' => tekst.push('\\'),
                        'n' => tekst.push('\n'),
                        _ => return None,
                    },
                    inny => tekst.push(inny),
                }
            }
            // Po cudzysłowie zamykającym musi być spacja albo koniec linijki.
            if znaki.peek().is_some_and(|&nastepny| nastepny != ' ') {
                return None;
            }
            pola.push(Pole::Tekst(tekst));
        } else {
            let mut slowo = String::new();
            while let Some(&nastepny) = znaki.peek() {
                if nastepny == ' ' {
                    break;
                }
                if nastepny == '"' {
                    return None;
                }
                slowo.push(nastepny);
                znaki.next();
            }
            pola.push(Pole::Slowo(slowo));
        }
    }
    Some(pola)
}

fn w_cudzyslowie(tekst: &str) -> String {
    let mut wynik = String::with_capacity(tekst.len() + 2);
    wynik.push('"');
    for znak in tekst.chars() {
        match znak {
            '"' => wynik.push_str("\\\""),
            '\\' => wynik.push_str("\\\\"),
            '\n' => wynik.push_str("\\n"),
            '\r' => {}
            inny => wynik.push(inny),
        }
    }
    wynik.push('"');
    wynik
}

/// Kwota wpisu zawsze ze znakiem: „-39” wydatek, „+6000” wpływ.
fn kwota_ze_znakiem(tekst: &str) -> Option<i64> {
    let (znak, cyfry) = match tekst.as_bytes().first()? {
        b'+' => (1, &tekst[1..]),
        b'-' => (-1, &tekst[1..]),
        _ => return None,
    };
    if cyfry.is_empty() || !cyfry.bytes().all(|cyfra| cyfra.is_ascii_digit()) {
        return None;
    }
    Some(znak * cyfry.parse::<i64>().ok()?)
}

fn data_tekst(data: Data) -> String {
    format!("{:04}-{:02}-{:02}", data.rok, data.miesiac, data.dzien)
}

/// Liczba z dokładnie `cyfr` cyfr (bez znaku).
fn liczba(tekst: &str, cyfr: usize) -> Option<i64> {
    if tekst.len() != cyfr || !tekst.bytes().all(|cyfra| cyfra.is_ascii_digit()) {
        return None;
    }
    tekst.parse().ok()
}

fn miesiac_z_tekstu(tekst: &str) -> Option<(i32, u32)> {
    let (rok, miesiac) = tekst.split_once('-')?;
    let rok = liczba(rok, 4)? as i32;
    let miesiac = liczba(miesiac, 2)? as u32;
    (1..=12).contains(&miesiac).then_some((rok, miesiac))
}

fn data_z_tekstu(tekst: &str) -> Option<Data> {
    let (miesiac, dzien) = tekst.rsplit_once('-')?;
    let (rok, miesiac) = miesiac_z_tekstu(miesiac)?;
    let dzien = liczba(dzien, 2)? as u32;
    (1..=dni_w_miesiacu(rok, miesiac))
        .contains(&dzien)
        .then_some(Data::new(rok, miesiac, dzien))
}

impl Czas {
    /// „2026-11-28T14:03:05.120Z”.
    pub fn tekst(self) -> String {
        let dni = self.0.div_euclid(MS_DOBY);
        let ms_dnia = self.0.rem_euclid(MS_DOBY);
        format!(
            "{}T{:02}:{:02}:{:02}.{:03}Z",
            data_tekst(Data::z_dni_od_1970(dni)),
            ms_dnia / 3_600_000,
            ms_dnia / 60_000 % 60,
            ms_dnia / 1000 % 60,
            ms_dnia % 1000
        )
    }

    pub fn z_tekstu(tekst: &str) -> Option<Czas> {
        let (data, godzina) = tekst.split_once('T')?;
        let data = data_z_tekstu(data)?;
        let godzina = godzina.strip_suffix('Z')?;
        let (hms, ms) = godzina.split_once('.')?;
        let mut czesci = hms.split(':');
        let godziny = liczba(czesci.next()?, 2)?;
        let minuty = liczba(czesci.next()?, 2)?;
        let sekundy = liczba(czesci.next()?, 2)?;
        let ms = liczba(ms, 3)?;
        if czesci.next().is_some() || godziny > 23 || minuty > 59 || sekundy > 59 {
            return None;
        }
        Some(Czas(
            data.dni_od_1970() * MS_DOBY
                + godziny * 3_600_000
                + minuty * 60_000
                + sekundy * 1000
                + ms,
        ))
    }
}

const MS_DOBY: i64 = 86_400_000;

#[cfg(test)]
mod tests {
    use super::*;

    fn wpis(kwota_zl: i64, nazwa: &str, kategoria: &str, data: Data) -> Wpis {
        Wpis {
            kwota_zl,
            nazwa: nazwa.to_string(),
            kategoria: kategoria.to_string(),
            data,
        }
    }

    // 2026-11-28T14:03:05Z = 1795874585 s (z `date -u`).
    const CZAS: Czas = Czas(1_795_874_585_120);

    #[test]
    fn czas_jako_tekst_i_z_powrotem() {
        assert_eq!(CZAS.tekst(), "2026-11-28T14:03:05.120Z");
        assert_eq!(Czas(-1000).tekst(), "1969-12-31T23:59:59.000Z");
        assert_eq!(Czas(1_709_164_800_000).tekst(), "2024-02-29T00:00:00.000Z");
        assert_eq!(Czas::z_tekstu("2026-11-28T14:03:05.120Z"), Some(CZAS));
        assert_eq!(Czas::z_tekstu("2026-11-28T14:03:05Z"), None);
        assert_eq!(Czas::z_tekstu("2026-13-28T14:03:05.120Z"), None);
    }

    #[test]
    fn linijka_wydatku_wplywu_i_notatki() {
        let wydatek = Zmiana::Wpis {
            id: "a7f3".into(),
            wpis: wpis(-39, "biedra", "Jedzenie", Data::new(2026, 11, 28)),
            notatka: None,
            wyciag: None,
            czas: CZAS,
        };
        assert_eq!(
            linijka(&wydatek),
            r#"wpis a7f3 2026-11-28 -39 "biedra" "Jedzenie" @2026-11-28T14:03:05.120Z"#
        );
        let wplyw = Zmiana::Wpis {
            id: "b2c1".into(),
            wpis: wpis(6000, "wypłata", "Wpływy", Data::new(2026, 11, 3)),
            notatka: Some("przelew od firmy".into()),
            wyciag: None,
            czas: CZAS,
        };
        assert_eq!(
            linijka(&wplyw),
            r#"wpis b2c1 2026-11-03 +6000 "wypłata" "Wpływy" "przelew od firmy" @2026-11-28T14:03:05.120Z"#
        );
    }

    #[test]
    fn linijki_usuniecia_limitu_i_poprawki() {
        assert_eq!(
            linijka(&Zmiana::Usuniecie {
                id: "a7f3".into(),
                czas: CZAS
            }),
            "usun a7f3 @2026-11-28T14:03:05.120Z"
        );
        assert_eq!(
            linijka(&Zmiana::Limit {
                rok: 2026,
                miesiac: 1,
                kategoria: "Jedzenie".into(),
                kwota_zl: 1000,
                czas: CZAS
            }),
            r#"limit 2026-01 "Jedzenie" 1000 @2026-11-28T14:03:05.120Z"#
        );
        assert_eq!(
            linijka(&Zmiana::PoprawkaKategorii {
                nazwa: "biedra".into(),
                kategoria: "Jedzenie".into(),
                czas: CZAS
            }),
            r#"kategoria "biedra" "Jedzenie" @2026-11-28T14:03:05.120Z"#
        );
    }

    #[test]
    fn cudzyslow_i_ukosnik_w_nazwie() {
        let zmiana = Zmiana::Wpis {
            id: "c1".into(),
            wpis: wpis(
                -12,
                r#"kawa "u Zdzicha" \ bar"#,
                "Kawiarnie",
                Data::new(2026, 11, 28),
            ),
            notatka: Some("linia 1\nlinia 2".into()),
            wyciag: None,
            czas: CZAS,
        };
        let tekst = linijka(&zmiana);
        assert_eq!(
            tekst,
            r#"wpis c1 2026-11-28 -12 "kawa \"u Zdzicha\" \\ bar" "Kawiarnie" "linia 1\nlinia 2" @2026-11-28T14:03:05.120Z"#
        );
        let plik = format!("budzet 1\n{tekst}\n");
        assert_eq!(odczytaj(&plik).unwrap().zmiany, vec![zmiana]);
    }

    /// Stały przykład pliku: ten tekst musi się zawsze wczytywać tak samo.
    const PRZYKLAD_WERSJI_1: &str = r#"budzet 1
# komentarz i pusta linijka niżej są pomijane

wpis a7f3 2026-11-28 -39 "biedra" "Jedzenie" @2026-11-28T14:03:05.120Z
wpis b2c1 2026-11-03 +6000 "wypłata" "Wpływy" "przelew od firmy" @2026-11-28T14:04:00.000Z
usun a7f3 @2026-11-28T15:00:00.000Z
limit 2026-11 "Jedzenie" 1000 @2026-11-28T14:05:00.000Z
kategoria "biedra" "Jedzenie" @2026-11-28T14:06:00.000Z
"#;

    #[test]
    fn staly_przyklad_wersji_1() {
        let odczyt = odczytaj(PRZYKLAD_WERSJI_1).unwrap();
        assert!(odczyt.bledne.is_empty());
        assert_eq!(
            odczyt.zmiany,
            vec![
                Zmiana::Wpis {
                    id: "a7f3".into(),
                    wpis: wpis(-39, "biedra", "Jedzenie", Data::new(2026, 11, 28)),
                    notatka: None,
                    wyciag: None,
                    czas: Czas(1_795_874_585_120),
                },
                Zmiana::Wpis {
                    id: "b2c1".into(),
                    wpis: wpis(6000, "wypłata", "Wpływy", Data::new(2026, 11, 3)),
                    notatka: Some("przelew od firmy".into()),
                    wyciag: None,
                    czas: Czas(1_795_874_640_000),
                },
                Zmiana::Usuniecie {
                    id: "a7f3".into(),
                    czas: Czas(1_795_878_000_000),
                },
                Zmiana::Limit {
                    rok: 2026,
                    miesiac: 11,
                    kategoria: "Jedzenie".into(),
                    kwota_zl: 1000,
                    czas: Czas(1_795_874_700_000),
                },
                Zmiana::PoprawkaKategorii {
                    nazwa: "biedra".into(),
                    kategoria: "Jedzenie".into(),
                    czas: Czas(1_795_874_760_000),
                },
            ]
        );
    }

    fn wyciag_listopada() -> WczytanyWyciag {
        WczytanyWyciag {
            id: "ing-2026-11".into(),
            bank: Bank::Ing,
            pierwszy_dzien: Data::new(2026, 11, 1),
            ostatni_dzien: Data::new(2026, 11, 28),
            plik: r#"Lista_transakcji "listopad" żółć.csv"#.into(),
            liczba_wpisow: 42,
        }
    }

    #[test]
    fn linijki_wyciagu_i_nazwy_z_banku() {
        let wyciag = Zmiana::Wyciag {
            wyciag: wyciag_listopada(),
            czas: CZAS,
        };
        let nazwa = Zmiana::NazwaZBanku {
            surowa: "ŻABKA Z1234 K.1 WROCŁAW".into(),
            nazwa: r#"Żabka "pod domem""#.into(),
            czas: CZAS,
        };
        assert_eq!(
            linijka(&wyciag),
            r#"wyciag ing-2026-11 ING 2026-11-01 2026-11-28 "Lista_transakcji \"listopad\" żółć.csv" 42 @2026-11-28T14:03:05.120Z"#
        );
        assert_eq!(
            linijka(&nazwa),
            r#"nazwa-z-banku "ŻABKA Z1234 K.1 WROCŁAW" "Żabka \"pod domem\"" @2026-11-28T14:03:05.120Z"#
        );
        let revolut = Zmiana::Wyciag {
            wyciag: WczytanyWyciag {
                id: "r1".into(),
                bank: Bank::Revolut,
                pierwszy_dzien: Data::new(2026, 10, 31),
                ostatni_dzien: Data::new(2026, 11, 2),
                plik: "account-statement.csv".into(),
                liczba_wpisow: 0,
            },
            czas: CZAS,
        };
        assert_eq!(
            linijka(&revolut),
            r#"wyciag r1 Revolut 2026-10-31 2026-11-02 "account-statement.csv" 0 @2026-11-28T14:03:05.120Z"#
        );
        let plik = format!(
            "budzet 2\n{}\n{}\n{}\n",
            linijka(&wyciag),
            linijka(&nazwa),
            linijka(&revolut)
        );
        let odczyt = odczytaj(&plik).unwrap();
        assert!(odczyt.bledne.is_empty());
        assert_eq!(odczyt.zmiany, vec![wyciag, nazwa, revolut]);
    }

    #[test]
    fn wpis_ze_znacznikiem_wyciagu() {
        let bez_notatki = Zmiana::Wpis {
            id: "w1".into(),
            wpis: wpis(-40, "Żabka", "Jedzenie", Data::new(2026, 11, 27)),
            notatka: None,
            wyciag: Some("ing-2026-11".into()),
            czas: CZAS,
        };
        let z_notatka = Zmiana::Wpis {
            id: "w2".into(),
            wpis: wpis(-12, "kawa", "Kawiarnie", Data::new(2026, 11, 27)),
            notatka: Some("KAWIARNIA \"ZIARNO\" 11,99 zł".into()),
            wyciag: Some("ing-2026-11".into()),
            czas: CZAS,
        };
        assert_eq!(
            linijka(&bez_notatki),
            r#"wpis w1 2026-11-27 -40 "Żabka" "Jedzenie" wyciag=ing-2026-11 @2026-11-28T14:03:05.120Z"#
        );
        assert_eq!(
            linijka(&z_notatka),
            r#"wpis w2 2026-11-27 -12 "kawa" "Kawiarnie" "KAWIARNIA \"ZIARNO\" 11,99 zł" wyciag=ing-2026-11 @2026-11-28T14:03:05.120Z"#
        );
        let plik = format!(
            "budzet 2\n{}\n{}\n",
            linijka(&bez_notatki),
            linijka(&z_notatka)
        );
        assert_eq!(
            odczytaj(&plik).unwrap().zmiany,
            vec![bez_notatki, z_notatka]
        );
    }

    #[test]
    fn linijki_wersji_2_w_pliku_wersji_1_sa_bledne() {
        let plik = r#"budzet 1
wpis a1 2026-11-28 -39 "biedra" "Jedzenie" @2026-11-28T14:03:05.120Z
wpis a2 2026-11-28 -39 "biedra" "Jedzenie" wyciag=ing-2026-11 @2026-11-28T14:03:05.120Z
wyciag ing-2026-11 ING 2026-11-01 2026-11-28 "lista.csv" 42 @2026-11-28T14:03:05.120Z
nazwa-z-banku "ŻABKA Z1234" "Żabka" @2026-11-28T14:03:05.120Z
"#;
        let odczyt = odczytaj(plik).unwrap();
        assert_eq!(odczyt.zmiany.len(), 1);
        assert_eq!(
            odczyt.bledne.iter().map(|b| b.numer).collect::<Vec<_>>(),
            vec![3, 4, 5]
        );
    }

    #[test]
    fn bledne_linijki_wersji_2() {
        let plik = r#"budzet 2
wpis a1 2026-11-28 -39 "biedra" "Jedzenie" wyciag= @2026-11-28T14:03:05.120Z
wpis a2 2026-11-28 -39 "biedra" "Jedzenie" wyciag=w1 "notatka po znaczniku" @2026-11-28T14:03:05.120Z
wpis a3 2026-11-28 -39 "biedra" "Jedzenie" bank=w1 @2026-11-28T14:03:05.120Z
wpis a4 2026-11-28 -39 "biedra" "Jedzenie" wyciag=w1 wyciag=w2 @2026-11-28T14:03:05.120Z
wyciag w1 mBank 2026-11-01 2026-11-28 "lista.csv" 42 @2026-11-28T14:03:05.120Z
wyciag w1 ING 2026-11-01 2026-11-31 "lista.csv" 42 @2026-11-28T14:03:05.120Z
wyciag w1 ING 2026-11-01 2026-11-28 "lista.csv" -3 @2026-11-28T14:03:05.120Z
wyciag w1 ING 2026-11-01 2026-11-28 lista.csv 42 @2026-11-28T14:03:05.120Z
wyciag w1 ING 2026-11-01 2026-11-28 "lista.csv" @2026-11-28T14:03:05.120Z
nazwa-z-banku "ŻABKA Z1234" @2026-11-28T14:03:05.120Z
nazwa-z-banku "ŻABKA Z1234" "Żabka" "za dużo" @2026-11-28T14:03:05.120Z
"#;
        let odczyt = odczytaj(plik).unwrap();
        assert!(odczyt.zmiany.is_empty(), "{:?}", odczyt.zmiany);
        assert_eq!(
            odczyt.bledne.iter().map(|b| b.numer).collect::<Vec<_>>(),
            vec![2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]
        );
    }

    #[test]
    fn ktore_zmiany_wymagaja_wersji_2() {
        let zwykly = Zmiana::Wpis {
            id: "a".into(),
            wpis: wpis(-39, "biedra", "Jedzenie", Data::new(2026, 11, 28)),
            notatka: Some("notatka".into()),
            wyciag: None,
            czas: CZAS,
        };
        let z_wyciagu = Zmiana::Wpis {
            id: "a".into(),
            wpis: wpis(-39, "biedra", "Jedzenie", Data::new(2026, 11, 28)),
            notatka: None,
            wyciag: Some("w1".into()),
            czas: CZAS,
        };
        let limit = Zmiana::Limit {
            rok: 2026,
            miesiac: 11,
            kategoria: "Jedzenie".into(),
            kwota_zl: 1000,
            czas: CZAS,
        };
        let wyciag = Zmiana::Wyciag {
            wyciag: wyciag_listopada(),
            czas: CZAS,
        };
        let nazwa = Zmiana::NazwaZBanku {
            surowa: "ŻABKA".into(),
            nazwa: "Żabka".into(),
            czas: CZAS,
        };
        assert_eq!(wymagana_wersja(&[]), 1);
        assert_eq!(wymagana_wersja(&[zwykly.clone(), limit.clone()]), 1);
        assert_eq!(wymagana_wersja(&[zwykly, z_wyciagu]), 2);
        assert_eq!(wymagana_wersja(&[limit, wyciag]), 2);
        assert_eq!(wymagana_wersja(&[nazwa]), 2);
    }

    #[test]
    fn linijki_roznych_i_cofniecia_roznych() {
        let rozne = Zmiana::Rozne {
            reczny: "a7f3".into(),
            z_wyciagu: "w1".into(),
            cofniete: false,
            czas: CZAS,
        };
        let cofniete = Zmiana::Rozne {
            reczny: "a7f3".into(),
            z_wyciagu: "w1".into(),
            cofniete: true,
            czas: CZAS,
        };
        assert_eq!(linijka(&rozne), "rozne a7f3 w1 @2026-11-28T14:03:05.120Z");
        assert_eq!(
            linijka(&cofniete),
            "rozne a7f3 w1 cofniete @2026-11-28T14:03:05.120Z"
        );
        assert_eq!(wymagana_wersja(std::slice::from_ref(&rozne)), 3);
        let plik = format!("budzet 3\n{}\n{}\n", linijka(&rozne), linijka(&cofniete));
        assert_eq!(odczytaj(&plik).unwrap().zmiany, vec![rozne, cofniete]);
    }

    #[test]
    fn bledne_linijki_roznych() {
        let plik = r#"budzet 3
rozne a7f3 @2026-11-28T14:03:05.120Z
rozne a7f3 w1 tak @2026-11-28T14:03:05.120Z
rozne a7f3 w1 cofniete za-duzo @2026-11-28T14:03:05.120Z
rozne "a7f3" w1 @2026-11-28T14:03:05.120Z
"#;
        let odczyt = odczytaj(plik).unwrap();
        assert!(odczyt.zmiany.is_empty(), "{:?}", odczyt.zmiany);
        assert_eq!(
            odczyt.bledne.iter().map(|b| b.numer).collect::<Vec<_>>(),
            vec![2, 3, 4, 5]
        );
    }

    #[test]
    fn rozne_w_pliku_wersji_2_sa_bledne() {
        let plik = "budzet 2\nrozne a7f3 w1 @2026-11-28T14:03:05.120Z\n";
        let odczyt = odczytaj(plik).unwrap();
        assert!(odczyt.zmiany.is_empty());
        assert_eq!(odczyt.bledne.len(), 1);
    }

    /// Stały przykład pliku w wersji 3: ten tekst musi się zawsze wczytywać tak samo.
    const PRZYKLAD_WERSJI_3: &str = r#"budzet 3
# wersja 3: pary dubli oznaczone „Różne”
wpis a7f3 2026-11-28 -39 "biedra" "Jedzenie" @2026-11-28T14:03:05.120Z
wpis w1 2026-11-27 -40 "Żabka" "Jedzenie" wyciag=ing-2026-11 @2026-11-28T16:00:00.000Z
rozne a7f3 w1 @2026-11-28T16:05:00.000Z
rozne a7f3 w1 cofniete @2026-11-28T16:06:00.000Z
"#;

    #[test]
    fn staly_przyklad_wersji_3() {
        let odczyt = odczytaj(PRZYKLAD_WERSJI_3).unwrap();
        assert!(odczyt.bledne.is_empty(), "{:?}", odczyt.bledne);
        assert_eq!(odczyt.zmiany.len(), 4);
        assert_eq!(
            odczyt.zmiany[2],
            Zmiana::Rozne {
                reczny: "a7f3".into(),
                z_wyciagu: "w1".into(),
                cofniete: false,
                czas: Czas::z_tekstu("2026-11-28T16:05:00.000Z").unwrap(),
            }
        );
        assert_eq!(
            odczyt.zmiany[3],
            Zmiana::Rozne {
                reczny: "a7f3".into(),
                z_wyciagu: "w1".into(),
                cofniete: true,
                czas: Czas::z_tekstu("2026-11-28T16:06:00.000Z").unwrap(),
            }
        );
    }

    #[test]
    fn wersja_z_naglowka() {
        assert_eq!(wersja_naglowka("budzet 1\nwpis …"), Some(1));
        assert_eq!(wersja_naglowka(" budzet 2 \r\n"), Some(2));
        assert_eq!(wersja_naglowka("budzet 7"), Some(7));
        assert_eq!(wersja_naglowka("notatki\nbudzet 1\n"), None);
        assert_eq!(wersja_naglowka(""), None);
    }

    /// Stały przykład pliku w wersji 2: ten tekst musi się zawsze wczytywać tak samo.
    const PRZYKLAD_WERSJI_2: &str = r#"budzet 2
# wersja 2: wczytane wyciągi, nazwy z banku i znacznik wyciągu przy wpisie

wpis a7f3 2026-11-28 -39 "biedra" "Jedzenie" @2026-11-28T14:03:05.120Z
wyciag ing-2026-11 ING 2026-11-01 2026-11-28 "Lista_transakcji_2026-11-28.csv" 2 @2026-11-28T16:00:00.000Z
wpis w1 2026-11-27 -40 "Żabka" "Jedzenie" "ŻABKA Z1234 K.1 WROCŁAW 39,99 PLN" wyciag=ing-2026-11 @2026-11-28T16:00:00.000Z
wpis w2 2026-11-03 +6000 "wypłata" "Wpływy" wyciag=ing-2026-11 @2026-11-28T16:00:00.000Z
nazwa-z-banku "ŻABKA Z1234 K.1 WROCŁAW" "Żabka" @2026-11-28T16:00:01.000Z
usun a7f3 @2026-11-28T15:00:00.000Z
limit 2026-11 "Jedzenie" 1000 @2026-11-28T14:05:00.000Z
kategoria "biedra" "Jedzenie" @2026-11-28T14:06:00.000Z
"#;

    #[test]
    fn staly_przyklad_wersji_2() {
        let odczyt = odczytaj(PRZYKLAD_WERSJI_2).unwrap();
        assert!(odczyt.bledne.is_empty(), "{:?}", odczyt.bledne);
        assert_eq!(
            odczyt.zmiany,
            vec![
                Zmiana::Wpis {
                    id: "a7f3".into(),
                    wpis: wpis(-39, "biedra", "Jedzenie", Data::new(2026, 11, 28)),
                    notatka: None,
                    wyciag: None,
                    czas: Czas(1_795_874_585_120),
                },
                Zmiana::Wyciag {
                    wyciag: WczytanyWyciag {
                        id: "ing-2026-11".into(),
                        bank: Bank::Ing,
                        pierwszy_dzien: Data::new(2026, 11, 1),
                        ostatni_dzien: Data::new(2026, 11, 28),
                        plik: "Lista_transakcji_2026-11-28.csv".into(),
                        liczba_wpisow: 2,
                    },
                    czas: Czas(1_795_881_600_000),
                },
                Zmiana::Wpis {
                    id: "w1".into(),
                    wpis: wpis(-40, "Żabka", "Jedzenie", Data::new(2026, 11, 27)),
                    notatka: Some("ŻABKA Z1234 K.1 WROCŁAW 39,99 PLN".into()),
                    wyciag: Some("ing-2026-11".into()),
                    czas: Czas(1_795_881_600_000),
                },
                Zmiana::Wpis {
                    id: "w2".into(),
                    wpis: wpis(6000, "wypłata", "Wpływy", Data::new(2026, 11, 3)),
                    notatka: None,
                    wyciag: Some("ing-2026-11".into()),
                    czas: Czas(1_795_881_600_000),
                },
                Zmiana::NazwaZBanku {
                    surowa: "ŻABKA Z1234 K.1 WROCŁAW".into(),
                    nazwa: "Żabka".into(),
                    czas: Czas(1_795_881_601_000),
                },
                Zmiana::Usuniecie {
                    id: "a7f3".into(),
                    czas: Czas(1_795_878_000_000),
                },
                Zmiana::Limit {
                    rok: 2026,
                    miesiac: 11,
                    kategoria: "Jedzenie".into(),
                    kwota_zl: 1000,
                    czas: Czas(1_795_874_700_000),
                },
                Zmiana::PoprawkaKategorii {
                    nazwa: "biedra".into(),
                    kategoria: "Jedzenie".into(),
                    czas: Czas(1_795_874_760_000),
                },
            ]
        );
    }

    #[test]
    fn bledne_linijki_pomijane_z_numerem() {
        let plik = "budzet 1\n\
                    wpis a1 2026-11-28 -39 \"biedra\" \"Jedzenie\" @2026-11-28T14:03:05.120Z\n\
                    wpis a2 2026-11-28 39zł \"kawa\" \"Kawiarnie\" @2026-11-28T14:03:05.120Z\n\
                    cos innego\n\
                    usun a1\n";
        let odczyt = odczytaj(plik).unwrap();
        assert_eq!(odczyt.zmiany.len(), 1);
        assert_eq!(
            odczyt.bledne,
            vec![
                BlednaLinijka {
                    numer: 3,
                    tresc:
                        "wpis a2 2026-11-28 39zł \"kawa\" \"Kawiarnie\" @2026-11-28T14:03:05.120Z"
                            .into()
                },
                BlednaLinijka {
                    numer: 4,
                    tresc: "cos innego".into()
                },
                BlednaLinijka {
                    numer: 5,
                    tresc: "usun a1".into()
                },
            ]
        );
    }

    #[test]
    fn naglowek_brakujacy_i_z_nowszej_wersji() {
        assert_eq!(naglowek(1), "budzet 1");
        assert_eq!(naglowek(2), "budzet 2");
        assert_eq!(odczytaj(""), Err(BladPliku::BrakNaglowka));
        assert_eq!(
            odczytaj("wpis a1 2026-11-28 -39 \"b\" \"Jedzenie\" @2026-11-28T14:03:05.120Z\n"),
            Err(BladPliku::BrakNaglowka)
        );
        assert_eq!(odczytaj("budzet 5\n"), Err(BladPliku::NowszaWersja(5)));
        assert_eq!(odczytaj("budzet 4\n"), Ok(OdczytanyPlik::default()));
        assert_eq!(odczytaj("budzet 3\n"), Ok(OdczytanyPlik::default()));
        assert_eq!(odczytaj("budzet 2\n"), Ok(OdczytanyPlik::default()));
        assert_eq!(odczytaj("budzet 1\n"), Ok(OdczytanyPlik::default()));
    }

    #[test]
    fn kwota_zero_bez_znaku_i_zla_data_to_bledy() {
        let plik = "budzet 1\n\
                    wpis a1 2026-11-28 39 \"biedra\" \"Jedzenie\" @2026-11-28T14:03:05.120Z\n\
                    wpis a2 2026-02-30 -39 \"biedra\" \"Jedzenie\" @2026-11-28T14:03:05.120Z\n\
                    limit 2026-13 \"Jedzenie\" 1000 @2026-11-28T14:03:05.120Z\n\
                    limit 2026-11 \"Jedzenie\" -5 @2026-11-28T14:03:05.120Z\n";
        let odczyt = odczytaj(plik).unwrap();
        assert!(odczyt.zmiany.is_empty());
        assert_eq!(
            odczyt.bledne.iter().map(|b| b.numer).collect::<Vec<_>>(),
            vec![2, 3, 4, 5]
        );
    }

    fn opis_zwierzat() -> OpisKategorii {
        OpisKategorii {
            id: "Zwierzęta".into(),
            nazwa: "Zwierzaki \"moje\"".into(),
            ikona: "paw-print".into(),
            kolor: "turkus".into(),
        }
    }

    #[test]
    fn linijki_kategorii_wersji_4() {
        let opis = Zmiana::OpisKategorii {
            opis: opis_zwierzat(),
            czas: CZAS,
        };
        let usunieta = Zmiana::UsunietaKategoria {
            id: "Kawiarnie".into(),
            cel: "Jedzenie".into(),
            czas: CZAS,
        };
        let kolejnosc = Zmiana::KolejnoscKategorii {
            ids: vec!["Zwierzęta".into(), "Dom".into()],
            czas: CZAS,
        };
        assert_eq!(
            linijka(&opis),
            r#"kategoria-opis "Zwierzęta" "Zwierzaki \"moje\"" paw-print turkus @2026-11-28T14:03:05.120Z"#
        );
        assert_eq!(
            linijka(&usunieta),
            r#"kategoria-usunieta "Kawiarnie" "Jedzenie" @2026-11-28T14:03:05.120Z"#
        );
        assert_eq!(
            linijka(&kolejnosc),
            r#"kolejnosc-kategorii "Zwierzęta" "Dom" @2026-11-28T14:03:05.120Z"#
        );
        for zmiana in [&opis, &usunieta, &kolejnosc] {
            assert_eq!(wymagana_wersja(std::slice::from_ref(zmiana)), 4);
        }
        let plik = format!(
            "budzet 4\n{}\n{}\n{}\n",
            linijka(&opis),
            linijka(&usunieta),
            linijka(&kolejnosc)
        );
        assert_eq!(
            odczytaj(&plik).unwrap().zmiany,
            vec![opis, usunieta, kolejnosc]
        );
    }

    #[test]
    fn bledne_linijki_kategorii() {
        let plik = r#"budzet 4
kategoria-opis "Zwierzęta" "Zwierzęta" paw-print @2026-11-28T14:03:05.120Z
kategoria-opis "Zwierzęta" "Zwierzęta" "paw-print" turkus @2026-11-28T14:03:05.120Z
kategoria-opis "Zwierzęta" "Zwierzęta" paw-print turkus nadmiar @2026-11-28T14:03:05.120Z
kategoria-opis "" "Zwierzęta" paw-print turkus @2026-11-28T14:03:05.120Z
kategoria-usunieta "Kawiarnie" @2026-11-28T14:03:05.120Z
kategoria-usunieta Kawiarnie "Jedzenie" @2026-11-28T14:03:05.120Z
kolejnosc-kategorii Dom @2026-11-28T14:03:05.120Z
"#;
        let odczyt = odczytaj(plik).unwrap();
        assert!(odczyt.zmiany.is_empty(), "{:?}", odczyt.zmiany);
        assert_eq!(
            odczyt.bledne.iter().map(|b| b.numer).collect::<Vec<_>>(),
            vec![2, 3, 4, 5, 6, 7, 8]
        );
    }

    #[test]
    fn kategorie_w_pliku_wersji_3_sa_bledne() {
        let plik =
            "budzet 3\nkategoria-usunieta \"Kawiarnie\" \"Jedzenie\" @2026-11-28T14:03:05.120Z\n";
        let odczyt = odczytaj(plik).unwrap();
        assert!(odczyt.zmiany.is_empty());
        assert_eq!(odczyt.bledne.len(), 1);
    }

    /// Stały przykład pliku w wersji 4: ten tekst musi się zawsze wczytywać tak samo.
    const PRZYKLAD_WERSJI_4: &str = r#"budzet 4
# wersja 4: własne kategorie
wpis a7f3 2026-11-28 -39 "karma" "Zwierzęta" @2026-11-28T14:03:05.120Z
kategoria-opis "Zwierzęta" "Zwierzęta" paw-print turkus @2026-11-28T14:00:00.000Z
kategoria-opis "Kawiarnie" "Kawa" coffee pomar @2026-11-28T14:01:00.000Z
kategoria-usunieta "Rozrywka" "Bez kategorii" @2026-11-28T14:02:00.000Z
kolejnosc-kategorii "Zwierzęta" "Jedzenie" @2026-11-28T14:04:00.000Z
"#;

    #[test]
    fn staly_przyklad_wersji_4() {
        let odczyt = odczytaj(PRZYKLAD_WERSJI_4).unwrap();
        assert!(odczyt.bledne.is_empty(), "{:?}", odczyt.bledne);
        assert_eq!(odczyt.zmiany.len(), 5);
        assert_eq!(
            odczyt.zmiany[2],
            Zmiana::OpisKategorii {
                opis: OpisKategorii {
                    id: "Kawiarnie".into(),
                    nazwa: "Kawa".into(),
                    ikona: "coffee".into(),
                    kolor: "pomar".into(),
                },
                czas: Czas::z_tekstu("2026-11-28T14:01:00.000Z").unwrap(),
            }
        );
        assert_eq!(
            odczyt.zmiany[3],
            Zmiana::UsunietaKategoria {
                id: "Rozrywka".into(),
                cel: "Bez kategorii".into(),
                czas: Czas::z_tekstu("2026-11-28T14:02:00.000Z").unwrap(),
            }
        );
        assert_eq!(
            odczyt.zmiany[4],
            Zmiana::KolejnoscKategorii {
                ids: vec!["Zwierzęta".into(), "Jedzenie".into()],
                czas: Czas::z_tekstu("2026-11-28T14:04:00.000Z").unwrap(),
            }
        );
    }
}
