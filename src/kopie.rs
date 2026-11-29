//! Kopia zapasowa raz dziennie: pliki danych urządzeń trafiają do `Kopie/RRRR-MM-DD/`
//! w folderze budżetu; zostaje 30 najnowszych dni.

use std::io;

use crate::data::Data;
use crate::folder::{Folder, polacz};

pub const FOLDER_KOPII: &str = "Kopie";
const ZOSTAWIANE_DNI: usize = 30;

/// Robi dzisiejszą kopię, jeśli jeszcze jej nie ma, i usuwa najstarsze dni ponad 30.
/// `Ok(true)` – kopia zrobiona; `Ok(false)` – dzisiejsza już była albo nie ma plików danych.
/// Kopia powstaje pod nazwą tymczasową i dostaje właściwą dopiero na końcu,
/// więc przerwana w połowie nigdy nie wygląda na kompletną.
pub fn zrob_kopie_dnia(folder: &dyn Folder, dzisiaj: Data) -> io::Result<bool> {
    let nazwa = nazwa_dnia(dzisiaj);
    let robocza_nazwa = format!(".{nazwa}.tmp");
    let w_kopiach = lista_lub_pusta(folder, FOLDER_KOPII)?;
    if w_kopiach.iter().any(|pozycja| pozycja.nazwa == nazwa) {
        return Ok(false);
    }
    let pliki = pliki_danych(folder)?;
    if pliki.is_empty() {
        return Ok(false);
    }

    let robocza = polacz(FOLDER_KOPII, &robocza_nazwa);
    if w_kopiach
        .iter()
        .any(|pozycja| pozycja.nazwa == robocza_nazwa)
    {
        folder.usun(&robocza)?;
    }
    folder.utworz_folder(&robocza)?;
    for (nazwa_pliku, tresc) in &pliki {
        folder.dopisz(&polacz(&robocza, nazwa_pliku), tresc)?;
    }
    folder.zmien_nazwe(&robocza, &nazwa)?;

    usun_najstarsze(folder)?;
    Ok(true)
}

fn lista_lub_pusta(folder: &dyn Folder, sciezka: &str) -> io::Result<Vec<crate::folder::Pozycja>> {
    match folder.lista(sciezka) {
        Ok(lista) => Ok(lista),
        Err(blad) if blad.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(blad) => Err(blad),
    }
}

fn nazwa_dnia(dzien: Data) -> String {
    format!("{:04}-{:02}-{:02}", dzien.rok, dzien.miesiac, dzien.dzien)
}

/// Dzień z nazwy „RRRR-MM-DD”; inne nazwy (także nieistniejące daty) to `None`.
fn dzien_z_nazwy(nazwa: &str) -> Option<Data> {
    let czesci: Vec<&str> = nazwa.split('-').collect();
    let [rok, miesiac, dzien] = czesci[..] else {
        return None;
    };
    let same_cyfry = |tekst: &str, dlugosc: usize| {
        tekst.len() == dlugosc && tekst.bytes().all(|znak| znak.is_ascii_digit())
    };
    if !(same_cyfry(rok, 4) && same_cyfry(miesiac, 2) && same_cyfry(dzien, 2)) {
        return None;
    }
    let data = Data::new(
        rok.parse().ok()?,
        miesiac.parse().ok()?,
        dzien.parse().ok()?,
    );
    data.istnieje().then_some(data)
}

/// Pliki urządzeń w samym folderze budżetu: `*.txt` z nagłówkiem `budzet …` w pierwszej linijce.
fn pliki_danych(folder: &dyn Folder) -> io::Result<Vec<(String, Vec<u8>)>> {
    let mut pliki = Vec::new();
    for pozycja in folder.lista("")? {
        if pozycja.folder || !pozycja.nazwa.ends_with(".txt") {
            continue;
        }
        let tresc = folder.czytaj(&pozycja.nazwa)?;
        if ma_naglowek_budzetu(&tresc) {
            pliki.push((pozycja.nazwa, tresc));
        }
    }
    Ok(pliki)
}

fn ma_naglowek_budzetu(tresc: &[u8]) -> bool {
    let pierwsza = tresc
        .split(|&bajt| bajt == b'\n')
        .next()
        .unwrap_or_default();
    String::from_utf8_lossy(pierwsza)
        .trim()
        .starts_with("budzet ")
}

/// Zostawia 30 najnowszych folderów dni; reszty zawartości `Kopie` nie rusza.
fn usun_najstarsze(folder: &dyn Folder) -> io::Result<()> {
    let mut dni: Vec<(Data, String)> = lista_lub_pusta(folder, FOLDER_KOPII)?
        .into_iter()
        .filter(|pozycja| pozycja.folder)
        .filter_map(|pozycja| dzien_z_nazwy(&pozycja.nazwa).map(|dzien| (dzien, pozycja.nazwa)))
        .collect();
    dni.sort();
    let do_usuniecia = dni.len().saturating_sub(ZOSTAWIANE_DNI);
    for (_, nazwa) in &dni[..do_usuniecia] {
        folder.usun(&polacz(FOLDER_KOPII, nazwa))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};

    /// Folder w katalogu tymczasowym, usuwany po teście (także po nieudanym).
    struct FolderTestu(PathBuf);

    impl FolderTestu {
        fn nowy(nazwa_testu: &str) -> Self {
            let sciezka = std::env::temp_dir()
                .join(format!("budzet-kopie-{}-{nazwa_testu}", std::process::id()));
            let _ = fs::remove_dir_all(&sciezka);
            fs::create_dir_all(&sciezka).unwrap();
            Self(sciezka)
        }

        fn zapisz(&self, nazwa: &str, tresc: &str) {
            fs::write(self.0.join(nazwa), tresc).unwrap();
        }

        fn kopie(&self) -> PathBuf {
            self.0.join("Kopie")
        }
    }

    impl Drop for FolderTestu {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn nazwy_w(folder: &Path) -> Vec<String> {
        let mut nazwy: Vec<String> = fs::read_dir(folder)
            .unwrap()
            .map(|wpis| wpis.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        nazwy.sort();
        nazwy
    }

    const DZIS: Data = Data {
        rok: 2026,
        miesiac: 11,
        dzien: 28,
    };

    #[test]
    fn pierwsza_kopia_dnia_zawiera_tylko_pliki_danych() {
        let budzet = FolderTestu::nowy("pierwsza_kopia");
        budzet.zapisz("laptop.txt", "budzet 1\nwpis\n");
        budzet.zapisz("telefon.txt", "budzet 1\n");
        budzet.zapisz(
            "telefon.sync-conflict-20261128-101010-ABCDEFG.txt",
            "budzet 1\nkonflikt\n",
        );
        budzet.zapisz("notatki.txt", "lista zakupów\n");
        budzet.zapisz("laptop.txt.bak", "budzet 1\n");
        budzet.zapisz(".syncthing.laptop.txt.tmp", "budzet 1\n");
        budzet.zapisz("~syncthing~laptop.txt.tmp", "budzet 1\n");
        budzet.zapisz("pusty.txt", "");
        fs::create_dir(budzet.0.join("katalog.txt")).unwrap();
        fs::create_dir(budzet.0.join("Wyciągi")).unwrap();
        budzet.zapisz("Wyciągi/bank.txt", "budzet 1\n");

        assert!(zrob_kopie_dnia(&budzet.0, DZIS).unwrap());

        assert_eq!(nazwy_w(&budzet.kopie()), ["2026-11-28"]);
        let kopia = budzet.kopie().join("2026-11-28");
        assert_eq!(
            nazwy_w(&kopia),
            [
                "laptop.txt",
                "telefon.sync-conflict-20261128-101010-ABCDEFG.txt",
                "telefon.txt",
            ]
        );
        assert_eq!(
            fs::read_to_string(kopia.join("laptop.txt")).unwrap(),
            "budzet 1\nwpis\n"
        );
    }

    #[test]
    fn druga_kopia_tego_samego_dnia_niczego_nie_zmienia() {
        let budzet = FolderTestu::nowy("druga_kopia");
        budzet.zapisz("laptop.txt", "budzet 1\nprzed\n");
        assert!(zrob_kopie_dnia(&budzet.0, DZIS).unwrap());

        budzet.zapisz("laptop.txt", "budzet 1\npo\n");
        budzet.zapisz("telefon.txt", "budzet 1\n");
        assert!(!zrob_kopie_dnia(&budzet.0, DZIS).unwrap());

        let kopia = budzet.kopie().join("2026-11-28");
        assert_eq!(nazwy_w(&budzet.kopie()), ["2026-11-28"]);
        assert_eq!(nazwy_w(&kopia), ["laptop.txt"]);
        assert_eq!(
            fs::read_to_string(kopia.join("laptop.txt")).unwrap(),
            "budzet 1\nprzed\n"
        );
    }

    #[test]
    fn zostaje_30_najnowszych_dni_a_obce_rzeczy_zostaja() {
        let budzet = FolderTestu::nowy("trzydziesci");
        budzet.zapisz("laptop.txt", "budzet 1\n");
        // 31 dni: 2026-10-28 … 2026-11-27.
        let mut dni: Vec<String> = (28..=31).map(|dzien| format!("2026-10-{dzien}")).collect();
        dni.extend((1..=27).map(|dzien| format!("2026-11-{dzien:02}")));
        assert_eq!(dni.len(), 31);
        for dzien in &dni {
            fs::create_dir_all(budzet.kopie().join(dzien)).unwrap();
            fs::write(budzet.kopie().join(dzien).join("laptop.txt"), "budzet 1\n").unwrap();
        }
        fs::create_dir(budzet.kopie().join("moje")).unwrap();
        fs::write(budzet.kopie().join("moje").join("x.txt"), "moje").unwrap();
        fs::create_dir(budzet.kopie().join("2026-02-30")).unwrap();
        fs::create_dir(budzet.kopie().join("2026-1-01")).unwrap();
        fs::write(budzet.kopie().join("2025-01-01"), "plik, nie folder").unwrap();

        assert!(zrob_kopie_dnia(&budzet.0, DZIS).unwrap());

        let mut oczekiwane: Vec<String> = dni[2..].to_vec();
        oczekiwane.push("2026-11-28".into());
        oczekiwane.extend(["2025-01-01", "2026-02-30", "2026-1-01", "moje"].map(String::from));
        oczekiwane.sort();
        assert_eq!(nazwy_w(&budzet.kopie()), oczekiwane);
        assert_eq!(nazwy_w(&budzet.kopie().join("moje")), ["x.txt"]);
    }

    #[test]
    fn bez_plikow_danych_nie_ma_kopii() {
        let budzet = FolderTestu::nowy("bez_plikow");
        budzet.zapisz("notatki.txt", "lista zakupów\n");

        assert!(!zrob_kopie_dnia(&budzet.0, DZIS).unwrap());

        assert!(!budzet.kopie().exists());
    }

    #[test]
    fn niedokonczona_kopia_tego_dnia_jest_zastepowana() {
        let budzet = FolderTestu::nowy("niedokonczona");
        budzet.zapisz("laptop.txt", "budzet 1\nnowe\n");
        let niedokonczona = budzet.kopie().join(".2026-11-28.tmp");
        fs::create_dir_all(&niedokonczona).unwrap();
        fs::write(niedokonczona.join("laptop.txt"), "budzet 1\nucięte").unwrap();
        fs::write(niedokonczona.join("stary.txt"), "budzet 1\n").unwrap();

        assert!(zrob_kopie_dnia(&budzet.0, DZIS).unwrap());

        assert_eq!(nazwy_w(&budzet.kopie()), ["2026-11-28"]);
        let kopia = budzet.kopie().join("2026-11-28");
        assert_eq!(nazwy_w(&kopia), ["laptop.txt"]);
        assert_eq!(
            fs::read_to_string(kopia.join("laptop.txt")).unwrap(),
            "budzet 1\nnowe\n"
        );
    }
}
