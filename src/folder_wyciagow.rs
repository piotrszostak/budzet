//! Folder „Wyciągi” w folderze budżetu: plik z banku wrzucony tutaj wczytuje się sam,
//! a po wczytaniu trafia do „Wyciągi/Wczytane” (oryginał zostaje, folder pokazuje tylko nowe).

use std::io;

use crate::folder::{Folder, polacz};
use crate::wyciag::{BladWyciagu, OdczytanyWyciag, odczytaj_wyciag};

pub const FOLDER_WYCIAGOW: &str = "Wyciągi";
pub const FOLDER_WCZYTANYCH: &str = "Wyciągi/Wczytane";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NowyWyciag {
    /// Nazwa pliku w „Wyciągi”.
    pub plik: String,
    pub wyciag: OdczytanyWyciag,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlednyPlik {
    pub plik: String,
    pub blad: BladWyciagu,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlikiWFolderze {
    /// W kolejności nazw plików.
    pub wyciagi: Vec<NowyWyciag>,
    pub bledne: Vec<BlednyPlik>,
}

/// Zakłada „Wyciągi/Wczytane”, żeby użytkownik widział, gdzie wrzucać pliki.
pub fn przygotuj(folder: &dyn Folder) -> io::Result<()> {
    folder.utworz_folder(FOLDER_WCZYTANYCH)
}

/// Odczytuje pliki leżące wprost w „Wyciągi”. Pomija podfoldery, pliki ukryte i tymczasowe
/// (np. Syncthinga w trakcie synchronizacji). Brak folderu = nic do wczytania.
pub fn nowe_pliki(folder: &dyn Folder) -> io::Result<PlikiWFolderze> {
    let pozycje = match folder.lista(FOLDER_WYCIAGOW) {
        Ok(pozycje) => pozycje,
        Err(blad) if blad.kind() == io::ErrorKind::NotFound => return Ok(PlikiWFolderze::default()),
        Err(blad) => return Err(blad),
    };
    let mut nazwy: Vec<String> = pozycje
        .into_iter()
        .filter(|pozycja| !pozycja.folder && !to_plik_tymczasowy(&pozycja.nazwa))
        .map(|pozycja| pozycja.nazwa)
        .collect();
    nazwy.sort();
    let mut wynik = PlikiWFolderze::default();
    for plik in nazwy {
        // Pliku, którego nie da się odczytać, nie zgłaszamy: reszta folderu wczytuje się dalej.
        let Ok(bajty) = folder.czytaj_bajty(&polacz(FOLDER_WYCIAGOW, &plik)) else {
            continue;
        };
        match odczytaj_wyciag(&bajty) {
            Ok(wyciag) => wynik.wyciagi.push(NowyWyciag { plik, wyciag }),
            Err(blad) => wynik.bledne.push(BlednyPlik { plik, blad }),
        }
    }
    Ok(wynik)
}

/// Przenosi wczytany plik do „Wyciągi/Wczytane”; gdy nazwa jest zajęta (ten sam plik
/// pobrany drugi raz), dostaje dopisek „ (2)”, „ (3)”…
pub fn odloz_wczytany(folder: &dyn Folder, plik: &str) -> io::Result<()> {
    folder.utworz_folder(FOLDER_WCZYTANYCH)?;
    let zajete: Vec<String> = folder
        .lista(FOLDER_WCZYTANYCH)?
        .into_iter()
        .map(|pozycja| pozycja.nazwa)
        .collect();
    let mut nazwa = plik.to_string();
    let mut numer = 2;
    while zajete.contains(&nazwa) {
        nazwa = z_numerem(plik, numer);
        numer += 1;
    }
    let mut sciezka = polacz(FOLDER_WYCIAGOW, plik);
    if nazwa != plik {
        folder.zmien_nazwe(&sciezka, &nazwa)?;
        sciezka = polacz(FOLDER_WYCIAGOW, &nazwa);
    }
    folder.przenies(&sciezka, FOLDER_WCZYTANYCH)
}

/// Zapisuje plik udostępniony z innej aplikacji do „Wyciągi” (dokładne bajty) i zwraca
/// nazwę, pod którą leży; zajęta nazwa dostaje „ (2)”, „ (3)”…
pub fn zapisz_do_wyciagow(folder: &dyn Folder, nazwa: &str, bajty: &[u8]) -> io::Result<String> {
    folder.utworz_folder(FOLDER_WCZYTANYCH)?;
    let zajete: Vec<String> = folder
        .lista(FOLDER_WYCIAGOW)?
        .into_iter()
        .map(|pozycja| pozycja.nazwa)
        .collect();
    let bazowa = nazwa_do_wyciagow(nazwa);
    let mut wolna = bazowa.clone();
    let mut numer = 2;
    while zajete.contains(&wolna) {
        wolna = z_numerem(&bazowa, numer);
        numer += 1;
    }
    folder.zapisz(&polacz(FOLDER_WYCIAGOW, &wolna), bajty)?;
    Ok(wolna)
}

/// Nazwa, której „Wyciągi” nie pominą: bez ukośników, bez kropki i „~” na początku,
/// bez końcówki pliku tymczasowego; pusta – „wyciąg.csv”.
fn nazwa_do_wyciagow(nazwa: &str) -> String {
    let nazwa = nazwa.replace(['/', '\\'], "_");
    let nazwa = nazwa.trim().trim_start_matches(['.', '~']);
    if nazwa.is_empty() {
        "wyciąg.csv".to_string()
    } else if to_plik_tymczasowy(nazwa) {
        format!("{nazwa}.csv")
    } else {
        nazwa.to_string()
    }
}

fn z_numerem(plik: &str, numer: u32) -> String {
    match plik.rsplit_once('.') {
        Some((nazwa, rozszerzenie)) if !nazwa.is_empty() => {
            format!("{nazwa} ({numer}).{rozszerzenie}")
        }
        _ => format!("{plik} ({numer})"),
    }
}

fn to_plik_tymczasowy(nazwa: &str) -> bool {
    nazwa.starts_with('.')
        || nazwa.starts_with('~')
        || [".tmp", ".part", ".crdownload"]
            .iter()
            .any(|koniec| nazwa.ends_with(koniec))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wyciag::Bank;
    use std::fs;
    use std::path::PathBuf;

    struct Tymczasowy(PathBuf);

    impl Drop for Tymczasowy {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn folder(nazwa: &str) -> Tymczasowy {
        let sciezka =
            std::env::temp_dir().join(format!("budzet-wyciagi-{nazwa}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&sciezka);
        fs::create_dir_all(&sciezka).unwrap();
        Tymczasowy(sciezka)
    }

    #[test]
    fn bez_folderu_wyciagow_nic_do_wczytania() {
        let f = folder("brak");
        assert_eq!(nowe_pliki(&f.0).unwrap(), PlikiWFolderze::default());
        przygotuj(&f.0).unwrap();
        assert!(f.0.join("Wyciągi/Wczytane").is_dir());
        assert_eq!(nowe_pliki(&f.0).unwrap(), PlikiWFolderze::default());
    }

    #[test]
    fn czyta_pliki_z_folderu_bez_wczytanych_ukrytych_i_tymczasowych() {
        let revolut = przyklad_albo_pomin!("revolut.csv");
        let ing = przyklad_albo_pomin!("ing.csv");
        let f = folder("czyta");
        let d: &dyn Folder = &f.0;
        przygotuj(d).unwrap();
        d.zapisz("Wyciągi/revolut.csv", &revolut).unwrap();
        d.zapisz("Wyciągi/Lista_transakcji.csv", &ing).unwrap();
        d.zapisz("Wyciągi/notatki.txt", b"to nie wyciag").unwrap();
        d.zapisz("Wyciągi/.syncthing.revolut.csv.tmp", &revolut)
            .unwrap();
        d.zapisz("Wyciągi/pobierane.csv.part", &revolut).unwrap();
        d.zapisz("Wyciągi/Wczytane/stary.csv", &revolut).unwrap();

        let pliki = nowe_pliki(d).unwrap();
        let wyciagi: Vec<(&str, Bank)> = pliki
            .wyciagi
            .iter()
            .map(|nowy| (nowy.plik.as_str(), nowy.wyciag.bank))
            .collect();
        assert_eq!(
            wyciagi,
            [
                ("Lista_transakcji.csv", Bank::Ing),
                ("revolut.csv", Bank::Revolut)
            ]
        );
        assert_eq!(
            pliki.bledne,
            [BlednyPlik {
                plik: "notatki.txt".into(),
                blad: BladWyciagu::NieznanyFormat
            }]
        );
    }

    #[test]
    fn wczytany_plik_przenoszony_a_zajeta_nazwa_dostaje_numer() {
        let revolut = przyklad_albo_pomin!("revolut.csv");
        let f = folder("odklada");
        let d: &dyn Folder = &f.0;
        przygotuj(d).unwrap();
        d.zapisz("Wyciągi/revolut.csv", &revolut).unwrap();
        odloz_wczytany(d, "revolut.csv").unwrap();
        d.zapisz("Wyciągi/revolut.csv", b"drugi").unwrap();
        odloz_wczytany(d, "revolut.csv").unwrap();
        d.zapisz("Wyciągi/revolut.csv", b"trzeci").unwrap();
        odloz_wczytany(d, "revolut.csv").unwrap();

        assert_eq!(nowe_pliki(d).unwrap(), PlikiWFolderze::default());
        assert_eq!(d.czytaj("Wyciągi/Wczytane/revolut.csv").unwrap(), revolut);
        assert_eq!(
            d.czytaj("Wyciągi/Wczytane/revolut (2).csv").unwrap(),
            b"drugi"
        );
        assert_eq!(
            d.czytaj("Wyciągi/Wczytane/revolut (3).csv").unwrap(),
            b"trzeci"
        );
    }

    #[test]
    fn udostepniony_plik_zapisany_bajt_w_bajt_pod_wolna_nazwa() {
        let ing = przyklad_albo_pomin!("ing.csv");
        let f = folder("udostepniony");
        let d: &dyn Folder = &f.0;
        przygotuj(d).unwrap();
        assert_eq!(
            zapisz_do_wyciagow(d, "Lista.csv", &ing).unwrap(),
            "Lista.csv"
        );
        assert_eq!(
            zapisz_do_wyciagow(d, "Lista.csv", &[0xb3, b'x']).unwrap(),
            "Lista (2).csv"
        );
        assert_eq!(d.czytaj_bajty("Wyciągi/Lista.csv").unwrap(), ing);
        assert_eq!(
            d.czytaj_bajty("Wyciągi/Lista (2).csv").unwrap(),
            [0xb3, b'x']
        );
    }

    #[test]
    fn udostepniony_plik_bez_nazwy_albo_z_ukryta_nazwa() {
        let ing = przyklad_albo_pomin!("ing.csv");
        let f = folder("nazwy");
        let d: &dyn Folder = &f.0;
        przygotuj(d).unwrap();
        assert_eq!(zapisz_do_wyciagow(d, "", &ing).unwrap(), "wyciąg.csv");
        assert_eq!(zapisz_do_wyciagow(d, "a/b.csv", &ing).unwrap(), "a_b.csv");
        // Nazwa ukryta albo tymczasowa byłaby pomijana w „Wyciągi”.
        assert_eq!(
            zapisz_do_wyciagow(d, ".lista.csv", &ing).unwrap(),
            "lista.csv"
        );
        assert_eq!(
            zapisz_do_wyciagow(d, "~x.part", &ing).unwrap(),
            "x.part.csv"
        );
        let nazwy: Vec<String> = nowe_pliki(d)
            .unwrap()
            .wyciagi
            .into_iter()
            .map(|nowy| nowy.plik)
            .collect();
        assert_eq!(nazwy, ["a_b.csv", "lista.csv", "wyciąg.csv", "x.part.csv"]);
    }

    #[test]
    fn numer_przed_rozszerzeniem() {
        assert_eq!(z_numerem("lista.csv", 2), "lista (2).csv");
        assert_eq!(z_numerem("lista", 2), "lista (2)");
        assert_eq!(z_numerem(".csv", 3), ".csv (3)");
    }
}
