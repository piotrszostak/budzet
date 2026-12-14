//! Folder budżetu na dysku: odczyt plików wszystkich urządzeń i dopisywanie
//! zmian do pliku tego urządzenia (`<urządzenie>.txt`).

use std::io;

use crate::folder::Folder;

use crate::plik_danych::{
    BladPliku, Zmiana, linijka, naglowek, odczytaj, wersja_naglowka, wyglada_na_plik_budzetu,
    wymagana_wersja,
};
use crate::scalanie::PlikUrzadzenia;
use crate::zapis_przez_kopie::dokoncz_przerwany_zapis;

const ROZSZERZENIE: &str = ".txt";

/// Coś w folderze, co aplikacja pominęła – do pokazania użytkownikowi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    BlednaLinijka {
        plik: String,
        numer: usize,
    },
    NowszaWersja {
        plik: String,
    },
    /// Plik budżetu, którego nie da się przeczytać w całości (błąd odczytu,
    /// zepsute kodowanie albo brak nagłówka przy linijkach zmian).
    NieczytelnyPlik {
        plik: String,
    },
}

impl Problem {
    pub fn komunikat(&self) -> String {
        match self {
            Problem::BlednaLinijka { plik, numer } => {
                format!("{plik}: linijka {numer} pominięta (nie da się jej odczytać)")
            }
            Problem::NowszaWersja { plik } => {
                format!(
                    "{plik}: zapisany nowszą wersją aplikacji – pominięty, zaktualizuj aplikację"
                )
            }
            Problem::NieczytelnyPlik { plik } => {
                format!("{plik}: nie da się odczytać pliku – jego wpisy są pominięte")
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WczytanyFolder {
    pub pliki: Vec<PlikUrzadzenia>,
    pub problemy: Vec<Problem>,
}

/// Czyta wszystkie pliki `*.txt` z nagłówkiem budżetu leżące bezpośrednio w folderze.
/// Pliki niewyglądające na budżet (cudze notatki, puste) są pomijane bez komunikatu;
/// plik budżetu, którego nie da się przeczytać, daje `Problem::NieczytelnyPlik`.
pub fn wczytaj_folder(folder: &dyn Folder) -> io::Result<WczytanyFolder> {
    let mut nazwy: Vec<String> = folder
        .lista("")?
        .into_iter()
        .filter(|pozycja| {
            !pozycja.folder
                && pozycja.nazwa.ends_with(ROZSZERZENIE)
                && !pozycja.nazwa.starts_with('.')
        })
        .map(|pozycja| pozycja.nazwa)
        .collect();
    nazwy.sort();

    let mut wczytany = WczytanyFolder::default();
    for nazwa in nazwy {
        let bajty = match folder.czytaj(&nazwa) {
            Ok(bajty) => bajty,
            // Zniknął między listą a odczytem (np. Syncthing podmienił plik) – nie ma czego zgłaszać.
            Err(blad) if blad.kind() == io::ErrorKind::NotFound => continue,
            Err(_) => {
                wczytany
                    .problemy
                    .push(Problem::NieczytelnyPlik { plik: nazwa });
                continue;
            }
        };
        let tekst = match String::from_utf8(bajty) {
            Ok(tekst) => tekst,
            Err(blad) => {
                if wyglada_na_plik_budzetu(&String::from_utf8_lossy(blad.as_bytes())) {
                    wczytany
                        .problemy
                        .push(Problem::NieczytelnyPlik { plik: nazwa });
                }
                continue;
            }
        };
        let urzadzenie = nazwa.trim_end_matches(ROZSZERZENIE).to_string();
        match odczytaj(&tekst) {
            Ok(odczyt) => {
                wczytany.problemy.extend(odczyt.bledne.iter().map(|bledna| {
                    Problem::BlednaLinijka {
                        plik: nazwa.clone(),
                        numer: bledna.numer,
                    }
                }));
                wczytany.pliki.push(PlikUrzadzenia {
                    urzadzenie,
                    zmiany: odczyt.zmiany,
                });
            }
            Err(BladPliku::NowszaWersja(_)) => {
                wczytany
                    .problemy
                    .push(Problem::NowszaWersja { plik: nazwa });
            }
            // Cudza notatka albo pusty plik (świeżo założony, Syncthing w trakcie) – bez komunikatu.
            Err(BladPliku::BrakNaglowka) if !wyglada_na_plik_budzetu(&tekst) => {}
            Err(BladPliku::BrakNaglowka) => {
                wczytany
                    .problemy
                    .push(Problem::NieczytelnyPlik { plik: nazwa });
            }
        }
    }
    Ok(wczytany)
}

/// Odtwarza plik tego urządzenia, gdy jego zapis od nowa (podbicie wersji) został
/// przerwany – zanim ktokolwiek go przeczyta. Plików innych urządzeń nie rusza.
pub fn dokoncz_zapis_urzadzenia(folder: &dyn Folder, urzadzenie: &str) -> io::Result<()> {
    dokoncz_przerwany_zapis(folder, &format!("{urzadzenie}{ROZSZERZENIE}")).map(|_| ())
}

/// Dopisuje zmiany na końcu pliku urządzenia; nowy plik zaczyna od nagłówka.
/// Gdy zmiany wymagają nowszej wersji formatu niż nagłówek pliku, plik jest
/// zapisywany od nowa z nowym nagłówkiem (stare linijki zostają bez zmian).
pub fn dopisz(folder: &dyn Folder, urzadzenie: &str, zmiany: &[Zmiana]) -> io::Result<()> {
    if !folder.dostepny() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "brak folderu budżetu",
        ));
    }
    dokoncz_zapis_urzadzenia(folder, urzadzenie)?;
    let sciezka = format!("{urzadzenie}{ROZSZERZENIE}");
    let dotychczas = match folder.czytaj(&sciezka) {
        Ok(bajty) => bajty,
        Err(blad) if blad.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(blad) => return Err(blad),
    };
    let mut nowe_linijki = String::new();
    for zmiana in zmiany {
        nowe_linijki.push_str(&linijka(zmiana));
        nowe_linijki.push('\n');
    }
    let potrzebna = wymagana_wersja(zmiany);
    if dotychczas.is_empty() {
        let tekst = format!("{}\n{nowe_linijki}", naglowek(potrzebna));
        return folder.dopisz(&sciezka, tekst.as_bytes());
    }
    let wersja_pliku = wersja_naglowka(&String::from_utf8_lossy(&dotychczas));
    if wersja_pliku.is_some_and(|wersja| wersja < potrzebna) {
        let mut tekst = format!("{}\n", naglowek(potrzebna)).into_bytes();
        if let Some(koniec_naglowka) = dotychczas.iter().position(|&bajt| bajt == b'\n') {
            tekst.extend_from_slice(&dotychczas[koniec_naglowka + 1..]);
        }
        if tekst.last() != Some(&b'\n') {
            tekst.push(b'\n');
        }
        tekst.extend_from_slice(nowe_linijki.as_bytes());
        return folder.zapisz(&sciezka, &tekst);
    }
    let mut tekst = String::new();
    if dotychczas.last() != Some(&b'\n') {
        tekst.push('\n');
    }
    tekst.push_str(&nowe_linijki);
    // Jedno zapisanie całości, żeby Syncthing nie złapał pół linijki.
    folder.dopisz(&sciezka, tekst.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Data;
    use crate::plik_danych::{Czas, WczytanyWyciag};
    use crate::szybki_wpis::Wpis;
    use crate::wyciag::Bank;
    use std::fs;
    use std::path::PathBuf;

    struct FolderTestowy(PathBuf);

    impl FolderTestowy {
        fn nowy(nazwa: &str) -> Self {
            let sciezka =
                std::env::temp_dir().join(format!("budzet-magazyn-{}-{nazwa}", std::process::id()));
            let _ = fs::remove_dir_all(&sciezka);
            fs::create_dir_all(&sciezka).unwrap();
            Self(sciezka)
        }
    }

    impl Drop for FolderTestowy {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn wpis(id: &str, nazwa: &str, czas: i64) -> Zmiana {
        Zmiana::Wpis {
            id: id.into(),
            wpis: Wpis {
                kwota_zl: -39,
                nazwa: nazwa.into(),
                kategoria: "Jedzenie".into(),
                data: Data::new(2026, 11, 28),
            },
            notatka: None,
            wyciag: None,
            czas: Czas(czas),
        }
    }

    #[test]
    fn dopisane_zmiany_wracaja_po_wczytaniu() {
        let folder = FolderTestowy::nowy("powrot");
        dopisz(&folder.0, "laptop", &[wpis("a", "biedra", 1000)]).unwrap();
        dopisz(&folder.0, "laptop", &[wpis("b", "kawa", 2000)]).unwrap();
        let tekst = fs::read_to_string(folder.0.join("laptop.txt")).unwrap();
        assert_eq!(
            tekst,
            "budzet 1\n\
             wpis a 2026-11-28 -39 \"biedra\" \"Jedzenie\" @1970-01-01T00:00:01.000Z\n\
             wpis b 2026-11-28 -39 \"kawa\" \"Jedzenie\" @1970-01-01T00:00:02.000Z\n"
        );
        let wczytany = wczytaj_folder(&folder.0).unwrap();
        assert_eq!(
            wczytany,
            WczytanyFolder {
                pliki: vec![PlikUrzadzenia {
                    urzadzenie: "laptop".into(),
                    zmiany: vec![wpis("a", "biedra", 1000), wpis("b", "kawa", 2000)],
                }],
                problemy: vec![],
            }
        );
    }

    #[test]
    fn czyta_pliki_urzadzen_a_pomija_obce_i_podfoldery() {
        let folder = FolderTestowy::nowy("obce");
        dopisz(&folder.0, "telefon", &[wpis("t", "kawa", 2000)]).unwrap();
        dopisz(&folder.0, "laptop", &[wpis("l", "biedra", 1000)]).unwrap();
        fs::write(folder.0.join("notatki.txt"), "lista zakupów\n").unwrap();
        fs::write(folder.0.join("zdjecie.jpg"), "xx").unwrap();
        fs::create_dir(folder.0.join("Kopie")).unwrap();
        fs::write(folder.0.join("Kopie/stary.txt"), "budzet 1\n").unwrap();
        let wczytany = wczytaj_folder(&folder.0).unwrap();
        let urzadzenia: Vec<&str> = wczytany
            .pliki
            .iter()
            .map(|p| p.urzadzenie.as_str())
            .collect();
        // Kolejność alfabetyczna, żeby wynik nie zależał od systemu plików.
        assert_eq!(urzadzenia, vec!["laptop", "telefon"]);
        assert!(wczytany.problemy.is_empty());
    }

    #[test]
    fn bledna_linijka_i_nowsza_wersja_jako_problemy() {
        let folder = FolderTestowy::nowy("problemy");
        fs::write(
            folder.0.join("laptop.txt"),
            "budzet 1\nwpis a 2026-11-28 -39 \"biedra\" \"Jedzenie\" @1970-01-01T00:00:01.000Z\nzepsute\n",
        )
        .unwrap();
        fs::write(folder.0.join("tablet.txt"), "budzet 7\ncokolwiek\n").unwrap();
        let wczytany = wczytaj_folder(&folder.0).unwrap();
        assert_eq!(wczytany.pliki.len(), 1);
        assert_eq!(wczytany.pliki[0].zmiany, vec![wpis("a", "biedra", 1000)]);
        assert_eq!(
            wczytany.problemy,
            vec![
                Problem::BlednaLinijka {
                    plik: "laptop.txt".into(),
                    numer: 3
                },
                Problem::NowszaWersja {
                    plik: "tablet.txt".into()
                },
            ]
        );
        assert_eq!(
            wczytany.problemy[0].komunikat(),
            "laptop.txt: linijka 3 pominięta (nie da się jej odczytać)"
        );
    }

    #[test]
    fn dopisanie_do_pliku_bez_konca_linii_nie_skleja_linijek() {
        let folder = FolderTestowy::nowy("bez-konca");
        fs::write(
            folder.0.join("laptop.txt"),
            "budzet 1\nwpis a 2026-11-28 -39 \"biedra\" \"Jedzenie\" @1970-01-01T00:00:01.000Z",
        )
        .unwrap();
        dopisz(&folder.0, "laptop", &[wpis("b", "kawa", 2000)]).unwrap();
        let wczytany = wczytaj_folder(&folder.0).unwrap();
        assert_eq!(wczytany.pliki[0].zmiany.len(), 2);
        assert!(wczytany.problemy.is_empty());
    }

    fn wyciag(id: &str, czas: i64) -> Zmiana {
        Zmiana::Wyciag {
            wyciag: WczytanyWyciag {
                id: id.into(),
                bank: Bank::Revolut,
                pierwszy_dzien: Data::new(2026, 11, 1),
                ostatni_dzien: Data::new(2026, 11, 28),
                plik: "wyciąg.csv".into(),
                liczba_wpisow: 1,
            },
            czas: Czas(czas),
        }
    }

    #[test]
    fn linijka_wersji_2_podbija_naglowek_i_zostawia_stare_linijki() {
        let folder = FolderTestowy::nowy("podbicie");
        dopisz(&folder.0, "laptop", &[wpis("a", "biedra", 1000)]).unwrap();
        dopisz(&folder.0, "laptop", &[wyciag("r1", 2000)]).unwrap();
        dopisz(&folder.0, "laptop", &[wpis("b", "kawa", 3000)]).unwrap();
        let tekst = fs::read_to_string(folder.0.join("laptop.txt")).unwrap();
        assert_eq!(
            tekst,
            "budzet 2\n\
             wpis a 2026-11-28 -39 \"biedra\" \"Jedzenie\" @1970-01-01T00:00:01.000Z\n\
             wyciag r1 Revolut 2026-11-01 2026-11-28 \"wyciąg.csv\" 1 @1970-01-01T00:00:02.000Z\n\
             wpis b 2026-11-28 -39 \"kawa\" \"Jedzenie\" @1970-01-01T00:00:03.000Z\n"
        );
        let wczytany = wczytaj_folder(&folder.0).unwrap();
        assert!(wczytany.problemy.is_empty());
        assert_eq!(
            wczytany.pliki[0].zmiany,
            vec![
                wpis("a", "biedra", 1000),
                wyciag("r1", 2000),
                wpis("b", "kawa", 3000)
            ]
        );
        // Bez pliku tymczasowego obok.
        assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);
    }

    #[test]
    fn nowy_plik_z_linijka_wersji_2_ma_od_razu_naglowek_2() {
        let folder = FolderTestowy::nowy("nowy-v2");
        dopisz(
            &folder.0,
            "telefon",
            &[wpis("a", "biedra", 1000), wyciag("r1", 1000)],
        )
        .unwrap();
        let tekst = fs::read_to_string(folder.0.join("telefon.txt")).unwrap();
        assert!(tekst.starts_with("budzet 2\nwpis a "), "{tekst}");
    }

    #[test]
    fn podbicie_naglowka_pliku_bez_konca_linii_nie_skleja_linijek() {
        let folder = FolderTestowy::nowy("podbicie-bez-konca");
        fs::write(
            folder.0.join("laptop.txt"),
            "budzet 1\n# moja notatka\nwpis a 2026-11-28 -39 \"biedra\" \"Jedzenie\" @1970-01-01T00:00:01.000Z",
        )
        .unwrap();
        dopisz(&folder.0, "laptop", &[wyciag("r1", 2000)]).unwrap();
        let tekst = fs::read_to_string(folder.0.join("laptop.txt")).unwrap();
        assert_eq!(
            tekst,
            "budzet 2\n\
             # moja notatka\n\
             wpis a 2026-11-28 -39 \"biedra\" \"Jedzenie\" @1970-01-01T00:00:01.000Z\n\
             wyciag r1 Revolut 2026-11-01 2026-11-28 \"wyciąg.csv\" 1 @1970-01-01T00:00:02.000Z\n"
        );
    }

    #[test]
    fn zwykly_wpis_nie_podbija_naglowka() {
        let folder = FolderTestowy::nowy("bez-podbicia");
        fs::write(folder.0.join("laptop.txt"), "budzet 1\n").unwrap();
        dopisz(&folder.0, "laptop", &[wpis("a", "biedra", 1000)]).unwrap();
        let tekst = fs::read_to_string(folder.0.join("laptop.txt")).unwrap();
        assert_eq!(
            tekst,
            "budzet 1\n\
             wpis a 2026-11-28 -39 \"biedra\" \"Jedzenie\" @1970-01-01T00:00:01.000Z\n"
        );
    }

    #[test]
    fn plik_budzetu_nie_utf8_jako_problem() {
        let folder = FolderTestowy::nowy("nie-utf8");
        fs::write(
            folder.0.join("telefon.txt"),
            b"budzet 1\nwpis a 2026-11-28 -39 \"bi\xffedra\" \"Jedzenie\" @1970-01-01T00:00:01.000Z\n",
        )
        .unwrap();
        let wczytany = wczytaj_folder(&folder.0).unwrap();
        assert!(wczytany.pliki.is_empty());
        assert_eq!(
            wczytany.problemy,
            vec![Problem::NieczytelnyPlik {
                plik: "telefon.txt".into()
            }]
        );
        assert_eq!(
            wczytany.problemy[0].komunikat(),
            "telefon.txt: nie da się odczytać pliku – jego wpisy są pominięte"
        );
    }

    #[test]
    fn plik_budzetu_bez_naglowka_jako_problem() {
        let folder = FolderTestowy::nowy("bez-naglowka");
        // Np. nagłówek zepsuty w edytorze, a linijki zmian zostały.
        fs::write(
            folder.0.join("telefon.txt"),
            "budzt 1\nwpis a 2026-11-28 -39 \"biedra\" \"Jedzenie\" @1970-01-01T00:00:01.000Z\n",
        )
        .unwrap();
        let wczytany = wczytaj_folder(&folder.0).unwrap();
        assert!(wczytany.pliki.is_empty());
        assert_eq!(
            wczytany.problemy,
            vec![Problem::NieczytelnyPlik {
                plik: "telefon.txt".into()
            }]
        );
    }

    #[test]
    fn pusty_plik_i_obce_pliki_bez_komunikatu() {
        let folder = FolderTestowy::nowy("pusty");
        // Pusty plik: świeżo założony przez inne urządzenie albo Syncthing w trakcie.
        fs::write(folder.0.join("telefon.txt"), "").unwrap();
        fs::write(folder.0.join("notatki.txt"), "lista zakupów\n").unwrap();
        // Cudza notatka w innym kodowaniu (Windows-1250).
        fs::write(folder.0.join("stare.txt"), b"lista zakup\xf3w\n").unwrap();
        let wczytany = wczytaj_folder(&folder.0).unwrap();
        assert!(wczytany.pliki.is_empty());
        assert!(wczytany.problemy.is_empty());
    }

    #[test]
    fn kopia_konfliktu_syncthinga_nie_dubluje_wpisow() {
        let folder = FolderTestowy::nowy("konflikt");
        dopisz(
            &folder.0,
            "telefon",
            &[wpis("a", "biedra", 1000), wpis("b", "kawa", 2000)],
        )
        .unwrap();
        fs::copy(
            folder.0.join("telefon.txt"),
            folder
                .0
                .join("telefon.sync-conflict-20261201-120000-ABCDEFG.txt"),
        )
        .unwrap();
        let wczytany = wczytaj_folder(&folder.0).unwrap();
        assert_eq!(wczytany.pliki.len(), 2);
        assert!(wczytany.problemy.is_empty());
        let dane = crate::scalanie::scal(&wczytany.pliki);
        let id: Vec<&str> = dane.wpisy.iter().map(|w| w.id.as_str()).collect();
        assert_eq!(id, vec!["a", "b"]);
    }

    #[test]
    fn przerwane_podbicie_naglowka_jest_dokonczone_przed_nastepnym_dopisaniem() {
        use crate::zapis_przez_kopie::atrapa::FolderWPamieci;
        let stary = format!("budzet 1\n{}\n", linijka(&wpis("a", "biedra", 1)));
        let folder = FolderWPamieci::z_plikami(&[("laptop.txt", stary.as_bytes())]);
        // Drugie nadpisanie (oryginału) przerwane w połowie – jak zabita aplikacja.
        folder.przerwij_nadpisanie.set(Some(2));
        assert!(dopisz(&folder, "laptop", &[wyciag("b", 2)]).is_err());
        let pelny = folder.tresc(".laptop.txt.gotowy.tmp").unwrap();

        folder.przerwij_nadpisanie.set(None);
        dokoncz_zapis_urzadzenia(&folder, "laptop").unwrap();
        assert_eq!(folder.tresc("laptop.txt").unwrap(), pelny);
        assert_eq!(folder.nazwy(), ["laptop.txt"]);

        // To samo robi samo dopisanie, zanim przeczyta plik.
        let folder = FolderWPamieci::z_plikami(&[("laptop.txt", stary.as_bytes())]);
        folder.przerwij_nadpisanie.set(Some(2));
        assert!(dopisz(&folder, "laptop", &[wyciag("b", 2)]).is_err());
        folder.przerwij_nadpisanie.set(None);
        dopisz(&folder, "laptop", &[wpis("c", "paczkomat", 3)]).unwrap();
        let mut oczekiwany = pelny.clone();
        oczekiwany
            .extend_from_slice(format!("{}\n", linijka(&wpis("c", "paczkomat", 3))).as_bytes());
        assert_eq!(folder.tresc("laptop.txt").unwrap(), oczekiwany);
        assert_eq!(folder.nazwy(), ["laptop.txt"]);
    }

    #[test]
    fn brak_folderu_to_blad() {
        let folder = FolderTestowy::nowy("brak");
        let brak = folder.0.join("nie-ma");
        assert!(wczytaj_folder(&brak).is_err());
        assert!(dopisz(&brak, "laptop", &[wpis("a", "x", 1)]).is_err());
    }
}
