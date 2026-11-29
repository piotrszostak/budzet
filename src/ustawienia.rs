//! Ustawienia tego urządzenia (poza folderem Syncthinga): wybrany folder budżetu
//! i nazwa urządzenia, od której pochodzi nazwa jego pliku z danymi.
//! Folder to ścieżka (Linux) albo adres `content://…` z systemowego okna wyboru (Android).
//!
//! ```text
//! folder = /home/ja/Syncthing/Budzet
//! urzadzenie = laptop
//! ```

use std::fs;
use std::io;
use std::path::Path;

use crate::kategorie::bez_polskich_liter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ustawienia {
    pub folder: Option<String>,
    pub urzadzenie: String,
}

impl Ustawienia {
    pub fn z_tekstu(tekst: &str, domyslne_urzadzenie: &str) -> Self {
        let mut ustawienia = Self {
            folder: None,
            urzadzenie: nazwa_urzadzenia(domyslne_urzadzenie),
        };
        for linijka in tekst.lines() {
            let Some((klucz, wartosc)) = linijka.split_once('=') else {
                continue;
            };
            let wartosc = wartosc.trim();
            if wartosc.is_empty() {
                continue;
            }
            match klucz.trim() {
                "folder" => ustawienia.folder = Some(wartosc.to_string()),
                "urzadzenie" => ustawienia.urzadzenie = nazwa_urzadzenia(wartosc),
                _ => {}
            }
        }
        ustawienia
    }

    pub fn tekst(&self) -> String {
        let mut tekst = String::new();
        if let Some(folder) = &self.folder {
            tekst.push_str(&format!("folder = {folder}\n"));
        }
        tekst.push_str(&format!("urzadzenie = {}\n", self.urzadzenie));
        tekst
    }

    pub fn wczytaj(sciezka: &Path, domyslne_urzadzenie: &str) -> Self {
        let tekst = fs::read_to_string(sciezka).unwrap_or_default();
        Self::z_tekstu(&tekst, domyslne_urzadzenie)
    }

    pub fn zapisz(&self, sciezka: &Path) -> io::Result<()> {
        if let Some(nadrzedny) = sciezka.parent() {
            fs::create_dir_all(nadrzedny)?;
        }
        fs::write(sciezka, self.tekst())
    }
}

/// Nazwa urządzenia nadająca się na nazwę pliku: małe litery bez polskich znaków,
/// cyfry i „-”; pusta → „urzadzenie”.
pub fn nazwa_urzadzenia(tekst: &str) -> String {
    let mut nazwa = String::new();
    for znak in bez_polskich_liter(&tekst.trim().to_lowercase()).chars() {
        if znak.is_ascii_lowercase() || znak.is_ascii_digit() {
            nazwa.push(znak);
        } else if !nazwa.is_empty() && !nazwa.ends_with('-') {
            nazwa.push('-');
        }
    }
    let nazwa = nazwa.trim_end_matches('-');
    if nazwa.is_empty() {
        "urzadzenie".to_string()
    } else {
        nazwa.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odczyt_i_zapis_ustawien() {
        let ustawienia = Ustawienia {
            folder: Some("/home/ja/Syncthing/Budżet domowy".into()),
            urzadzenie: "laptop".into(),
        };
        let tekst = ustawienia.tekst();
        assert_eq!(
            tekst,
            "folder = /home/ja/Syncthing/Budżet domowy\nurzadzenie = laptop\n"
        );
        assert_eq!(Ustawienia::z_tekstu(&tekst, "inne"), ustawienia);
    }

    #[test]
    fn brak_ustawien_to_brak_folderu_i_domyslna_nazwa() {
        assert_eq!(
            Ustawienia::z_tekstu("", "telefon"),
            Ustawienia {
                folder: None,
                urzadzenie: "telefon".into()
            }
        );
        assert_eq!(
            Ustawienia::z_tekstu("# komentarz\nfolder =   \ncos = x\n", "telefon"),
            Ustawienia {
                folder: None,
                urzadzenie: "telefon".into()
            }
        );
    }

    #[test]
    fn adres_folderu_z_androida_wraca_bez_zmian() {
        let adres = "content://com.android.externalstorage.documents/tree/primary%3Async%2Fbudzet";
        let ustawienia = Ustawienia {
            folder: Some(adres.into()),
            urzadzenie: "telefon".into(),
        };
        assert_eq!(
            Ustawienia::z_tekstu(&ustawienia.tekst(), "x")
                .folder
                .as_deref(),
            Some(adres)
        );
    }

    #[test]
    fn nazwa_urzadzenia_bezpieczna_dla_pliku() {
        assert_eq!(nazwa_urzadzenia("laptop"), "laptop");
        assert_eq!(nazwa_urzadzenia("Łukasz-PC"), "lukasz-pc");
        assert_eq!(nazwa_urzadzenia("mój laptop.local"), "moj-laptop-local");
        assert_eq!(nazwa_urzadzenia("  \n"), "urzadzenie");
        assert_eq!(nazwa_urzadzenia("../.."), "urzadzenie");
    }

    #[test]
    fn nazwa_urzadzenia_z_pliku_tez_oczyszczona() {
        assert_eq!(
            Ustawienia::z_tekstu("urzadzenie = Mój Laptop\n", "x").urzadzenie,
            "moj-laptop"
        );
    }
}
