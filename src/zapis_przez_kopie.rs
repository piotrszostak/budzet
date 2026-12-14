//! Zapis całego pliku odporny na przerwanie tam, gdzie system nie umie podmienić pliku
//! jedną zmianą nazwy (Android, folder wybrany w systemowym oknie: zmiana nazwy na zajętą
//! nazwę zwykle się nie udaje).
//!
//! Kolejność:
//! 1. treść trafia do `.<nazwa>.zapis.tmp` obok i jest odczytana z powrotem,
//! 2. kopia dostaje nazwę `.<nazwa>.gotowy.tmp` – od tej chwili wiadomo, że jest pełna,
//! 3. oryginał jest nadpisywany w miejscu i sprawdzany,
//! 4. kopia jest usuwana.
//!
//! Przerwanie w 1. zostawia nietknięty oryginał i niepełną kopię `zapis` (do usunięcia).
//! Przerwanie w 3. zostawia pełną kopię `gotowy`; [`dokoncz_przerwany_zapis`] przepisuje
//! ją do oryginału. Obie nazwy zaczynają się od kropki i kończą na `.tmp`, więc ani odczyt
//! folderu budżetu, ani kopie dnia, ani „Wyciągi” ich nie biorą.

use std::io;

use crate::folder::{Folder, polacz};

fn rozdziel(sciezka: &str) -> (&str, &str) {
    match sciezka.rsplit_once('/') {
        Some((folder, nazwa)) => (folder, nazwa),
        None => ("", sciezka),
    }
}

fn nazwa_zapisu(nazwa: &str) -> String {
    format!(".{nazwa}.zapis.tmp")
}

fn nazwa_gotowej(nazwa: &str) -> String {
    format!(".{nazwa}.gotowy.tmp")
}

fn nazwy_w(folder: &dyn Folder, sciezka: &str) -> io::Result<Vec<String>> {
    Ok(folder
        .lista(sciezka)?
        .into_iter()
        .filter(|pozycja| !pozycja.folder)
        .map(|pozycja| pozycja.nazwa)
        .collect())
}

/// Nadpisuje plik i sprawdza, czy ma dokładnie te bajty.
fn nadpisz_i_sprawdz(folder: &dyn Folder, sciezka: &str, bajty: &[u8]) -> io::Result<()> {
    folder.nadpisz(sciezka, bajty)?;
    if folder.czytaj_bajty(sciezka)? != bajty {
        return Err(io::Error::other(format!(
            "{sciezka}: zapisana treść się nie zgadza"
        )));
    }
    Ok(())
}

/// Zastępuje zawartość pliku tak, że po przerwaniu zawsze zostaje pełna treść:
/// stara w oryginale albo nowa w kopii `gotowy` (do przepisania przez
/// [`dokoncz_przerwany_zapis`]). Pozostałości po wcześniejszym zapisie tego pliku
/// są usuwane – nowa treść je zastępuje.
pub fn zapisz_przez_kopie(folder: &dyn Folder, sciezka: &str, bajty: &[u8]) -> io::Result<()> {
    let (nadrzedny, nazwa) = rozdziel(sciezka);
    let zapis = polacz(nadrzedny, &nazwa_zapisu(nazwa));
    let gotowy = polacz(nadrzedny, &nazwa_gotowej(nazwa));
    let obecne = nazwy_w(folder, nadrzedny)?;
    for stara in [&nazwa_zapisu(nazwa), &nazwa_gotowej(nazwa)] {
        if obecne.contains(stara) {
            folder.usun(&polacz(nadrzedny, stara))?;
        }
    }

    if let Err(blad) = nadpisz_i_sprawdz(folder, &zapis, bajty) {
        let _ = folder.usun(&zapis);
        return Err(blad);
    }
    folder.zmien_nazwe(&zapis, &nazwa_gotowej(nazwa))?;
    // Błąd tu zostawia pełną kopię `gotowy` – oryginału z niej nie usuwamy.
    nadpisz_i_sprawdz(folder, sciezka, bajty)?;
    folder.usun(&gotowy)
}

/// Kończy zapis pliku przerwany w [`zapisz_przez_kopie`]: pełna kopia `gotowy` trafia do
/// oryginału, niepełna kopia `zapis` jest usuwana. `Ok(true)`, gdy oryginał odtworzono.
/// Wołać przed odczytem pliku, który aplikacja sama zapisuje.
pub fn dokoncz_przerwany_zapis(folder: &dyn Folder, sciezka: &str) -> io::Result<bool> {
    let (nadrzedny, nazwa) = rozdziel(sciezka);
    let obecne = match nazwy_w(folder, nadrzedny) {
        Ok(nazwy) => nazwy,
        Err(blad) if blad.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(blad) => return Err(blad),
    };
    if obecne.contains(&nazwa_zapisu(nazwa)) {
        folder.usun(&polacz(nadrzedny, &nazwa_zapisu(nazwa)))?;
    }
    if !obecne.contains(&nazwa_gotowej(nazwa)) {
        return Ok(false);
    }
    let gotowy = polacz(nadrzedny, &nazwa_gotowej(nazwa));
    let bajty = folder.czytaj_bajty(&gotowy)?;
    nadpisz_i_sprawdz(folder, sciezka, &bajty)?;
    folder.usun(&gotowy)?;
    Ok(true)
}

/// Folder w pamięci do testów, z przerwaniem wybranego nadpisania w połowie.
#[cfg(test)]
pub(crate) mod atrapa {
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;
    use std::io;

    use crate::folder::{Folder, Pozycja};

    /// Płaski folder (ścieżki jako klucze). `zapisz` idzie przez
    /// [`super::zapisz_przez_kopie`], tak jak na Androidzie.
    #[derive(Default)]
    pub struct FolderWPamieci {
        pub pliki: RefCell<BTreeMap<String, Vec<u8>>>,
        /// Które z kolei `nadpisz` (od 1) zapisze tylko połowę i zwróci błąd – jak zabicie aplikacji.
        pub przerwij_nadpisanie: Cell<Option<usize>>,
        nadpisania: Cell<usize>,
    }

    impl FolderWPamieci {
        pub fn z_plikami(pliki: &[(&str, &[u8])]) -> Self {
            let folder = Self::default();
            for (nazwa, tresc) in pliki {
                folder
                    .pliki
                    .borrow_mut()
                    .insert(nazwa.to_string(), tresc.to_vec());
            }
            folder
        }

        pub fn tresc(&self, sciezka: &str) -> Option<Vec<u8>> {
            self.pliki.borrow().get(sciezka).cloned()
        }

        pub fn nazwy(&self) -> Vec<String> {
            self.pliki.borrow().keys().cloned().collect()
        }
    }

    fn brak(sciezka: &str) -> io::Error {
        io::Error::new(io::ErrorKind::NotFound, sciezka.to_string())
    }

    impl Folder for FolderWPamieci {
        fn dostepny(&self) -> bool {
            true
        }
        fn lista(&self, sciezka: &str) -> io::Result<Vec<Pozycja>> {
            assert!(sciezka.is_empty(), "atrapa ma tylko jeden poziom");
            Ok(self
                .nazwy()
                .into_iter()
                .map(|nazwa| Pozycja {
                    nazwa,
                    folder: false,
                })
                .collect())
        }
        fn czytaj(&self, sciezka: &str) -> io::Result<Vec<u8>> {
            self.tresc(sciezka).ok_or_else(|| brak(sciezka))
        }
        fn dopisz(&self, sciezka: &str, bajty: &[u8]) -> io::Result<()> {
            self.pliki
                .borrow_mut()
                .entry(sciezka.to_string())
                .or_default()
                .extend_from_slice(bajty);
            Ok(())
        }
        fn zapisz(&self, sciezka: &str, bajty: &[u8]) -> io::Result<()> {
            super::zapisz_przez_kopie(self, sciezka, bajty)
        }
        fn nadpisz(&self, sciezka: &str, bajty: &[u8]) -> io::Result<()> {
            let numer = self.nadpisania.get() + 1;
            self.nadpisania.set(numer);
            if self.przerwij_nadpisanie.get() == Some(numer) {
                let polowa = bajty[..bajty.len() / 2].to_vec();
                self.pliki.borrow_mut().insert(sciezka.to_string(), polowa);
                return Err(io::Error::other("przerwane"));
            }
            self.pliki
                .borrow_mut()
                .insert(sciezka.to_string(), bajty.to_vec());
            Ok(())
        }
        fn utworz_folder(&self, _sciezka: &str) -> io::Result<()> {
            Ok(())
        }
        fn usun(&self, sciezka: &str) -> io::Result<()> {
            self.pliki
                .borrow_mut()
                .remove(sciezka)
                .map(|_| ())
                .ok_or_else(|| brak(sciezka))
        }
        fn zmien_nazwe(&self, sciezka: &str, nowa_nazwa: &str) -> io::Result<()> {
            let mut pliki = self.pliki.borrow_mut();
            if pliki.contains_key(nowa_nazwa) {
                // Jak SAF: zajęta nazwa się nie udaje.
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    nowa_nazwa.to_string(),
                ));
            }
            let tresc = pliki.remove(sciezka).ok_or_else(|| brak(sciezka))?;
            pliki.insert(nowa_nazwa.to_string(), tresc);
            Ok(())
        }
        fn przenies(&self, _sciezka: &str, _do_folderu: &str) -> io::Result<()> {
            unimplemented!("niepotrzebne w testach zapisu")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::atrapa::FolderWPamieci;
    use super::*;

    const STARA: &[u8] = b"budzet 1\nwpis stary\n";
    const NOWA: &[u8] = b"budzet 2\nwpis stary\nwpis nowy\n";

    #[test]
    fn zapis_zastepuje_tresc_i_nie_zostawia_kopii() {
        let folder = FolderWPamieci::z_plikami(&[("laptop.txt", STARA)]);
        zapisz_przez_kopie(&folder, "laptop.txt", NOWA).unwrap();
        assert_eq!(folder.tresc("laptop.txt").unwrap(), NOWA);
        assert_eq!(folder.nazwy(), ["laptop.txt"]);
    }

    #[test]
    fn przerwanie_przy_kopii_zostawia_stara_tresc_a_dokonczenie_sprzata() {
        let folder = FolderWPamieci::z_plikami(&[("laptop.txt", STARA)]);
        folder.przerwij_nadpisanie.set(Some(1));
        assert!(zapisz_przez_kopie(&folder, "laptop.txt", NOWA).is_err());
        assert_eq!(folder.tresc("laptop.txt").unwrap(), STARA);

        // Gdyby niepełna kopia została (zabita aplikacja), następne otwarcie ją usuwa.
        folder
            .nadpisz(".laptop.txt.zapis.tmp", b"budzet 2\nwp")
            .unwrap();
        assert!(!dokoncz_przerwany_zapis(&folder, "laptop.txt").unwrap());
        assert_eq!(folder.tresc("laptop.txt").unwrap(), STARA);
        assert_eq!(folder.nazwy(), ["laptop.txt"]);
    }

    #[test]
    fn przerwanie_przy_oryginale_zostawia_pelna_kopie_do_odtworzenia() {
        let folder = FolderWPamieci::z_plikami(&[("laptop.txt", STARA)]);
        folder.przerwij_nadpisanie.set(Some(2));
        assert!(zapisz_przez_kopie(&folder, "laptop.txt", NOWA).is_err());
        assert_ne!(folder.tresc("laptop.txt").unwrap(), NOWA, "oryginał ucięty");
        assert_eq!(folder.tresc(".laptop.txt.gotowy.tmp").unwrap(), NOWA);

        assert!(dokoncz_przerwany_zapis(&folder, "laptop.txt").unwrap());
        assert_eq!(folder.tresc("laptop.txt").unwrap(), NOWA);
        assert_eq!(folder.nazwy(), ["laptop.txt"]);
    }

    #[test]
    fn nowy_zapis_zastepuje_pozostalosci_poprzedniego() {
        let folder = FolderWPamieci::z_plikami(&[
            ("laptop.txt", STARA),
            (".laptop.txt.zapis.tmp", b"budzet"),
            (".laptop.txt.gotowy.tmp", b"budzet 1\ninna\n"),
        ]);
        zapisz_przez_kopie(&folder, "laptop.txt", NOWA).unwrap();
        assert_eq!(folder.tresc("laptop.txt").unwrap(), NOWA);
        assert_eq!(folder.nazwy(), ["laptop.txt"]);
    }

    #[test]
    fn dokonczenie_bez_pozostalosci_niczego_nie_rusza() {
        let folder =
            FolderWPamieci::z_plikami(&[("laptop.txt", STARA), (".telefon.txt.gotowy.tmp", NOWA)]);
        assert!(!dokoncz_przerwany_zapis(&folder, "laptop.txt").unwrap());
        assert_eq!(folder.tresc("laptop.txt").unwrap(), STARA);
        assert_eq!(folder.nazwy().len(), 2, "cudzej kopii nie rusza");
    }

    #[test]
    fn plik_w_podfolderze_ma_kopie_obok() {
        assert_eq!(rozdziel("Wyciągi/lista.csv"), ("Wyciągi", "lista.csv"));
        assert_eq!(rozdziel("laptop.txt"), ("", "laptop.txt"));
    }
}
