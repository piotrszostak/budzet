//! Folder budżetu niezależnie od tego, jak system daje do niego dostęp:
//! na Linuksie zwykła ścieżka, na Androidzie folder wskazany w systemowym oknie wyboru.
//! Ścieżki wewnątrz folderu są względne, z „/” między częściami, np. `Kopie/2026-11-28/pc.txt`;
//! pusta ścieżka to sam folder budżetu.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pozycja {
    pub nazwa: String,
    pub folder: bool,
}

pub trait Folder {
    /// Czy folder budżetu nadal jest dostępny.
    fn dostepny(&self) -> bool;
    /// Pliki i podfoldery bezpośrednio w `sciezka`.
    fn lista(&self, sciezka: &str) -> io::Result<Vec<Pozycja>>;
    /// Zawartość pliku; brak pliku to błąd `NotFound`.
    fn czytaj(&self, sciezka: &str) -> io::Result<Vec<u8>>;
    /// Dopisuje na końcu pliku, zakładając go, gdy go nie ma.
    fn dopisz(&self, sciezka: &str, bajty: &[u8]) -> io::Result<()>;
    /// Zastępuje całą zawartość pliku, zakładając go, gdy go nie ma.
    fn zapisz(&self, sciezka: &str, bajty: &[u8]) -> io::Result<()>;
    /// Zastępuje zawartość pliku w miejscu, bez ochrony przed przerwaniem; podstawa dla
    /// [`crate::zapis_przez_kopie`]. Domyślnie to samo co `zapisz`.
    fn nadpisz(&self, sciezka: &str, bajty: &[u8]) -> io::Result<()> {
        self.zapisz(sciezka, bajty)
    }
    /// Zakłada folder (razem z brakującymi nadrzędnymi).
    fn utworz_folder(&self, sciezka: &str) -> io::Result<()>;
    /// Usuwa plik albo folder z całą zawartością.
    fn usun(&self, sciezka: &str) -> io::Result<()>;
    /// Zmienia nazwę pliku albo folderu; zostaje w tym samym folderze nadrzędnym.
    fn zmien_nazwe(&self, sciezka: &str, nowa_nazwa: &str) -> io::Result<()>;
    /// Dokładne bajty pliku (np. CSV z banku w cp1250). `czytaj` może na Androidzie
    /// przejść przez tekst UTF-8, więc pliki spoza aplikacji czytaj tym.
    fn czytaj_bajty(&self, sciezka: &str) -> io::Result<Vec<u8>> {
        self.czytaj(sciezka)
    }
    /// Przenosi plik do istniejącego folderu `do_folderu` z tą samą nazwą;
    /// gdy plik o tej nazwie już tam jest – błąd `AlreadyExists`, nic się nie zmienia.
    fn przenies(&self, sciezka: &str, do_folderu: &str) -> io::Result<()>;
}

/// Łączy części ścieżki względnej.
pub fn polacz(folder: &str, nazwa: &str) -> String {
    if folder.is_empty() {
        nazwa.to_string()
    } else {
        format!("{folder}/{nazwa}")
    }
}

fn pelna(folder: &Path, sciezka: &str) -> PathBuf {
    sciezka
        .split('/')
        .filter(|czesc| !czesc.is_empty())
        .fold(folder.to_path_buf(), |pelna, czesc| pelna.join(czesc))
}

impl Folder for Path {
    fn dostepny(&self) -> bool {
        self.is_dir()
    }

    fn lista(&self, sciezka: &str) -> io::Result<Vec<Pozycja>> {
        let mut pozycje = Vec::new();
        for wpis in fs::read_dir(pelna(self, sciezka))? {
            let wpis = wpis?;
            let Some(nazwa) = wpis.file_name().to_str().map(str::to_string) else {
                continue;
            };
            pozycje.push(Pozycja {
                nazwa,
                folder: wpis.file_type()?.is_dir(),
            });
        }
        Ok(pozycje)
    }

    fn czytaj(&self, sciezka: &str) -> io::Result<Vec<u8>> {
        fs::read(pelna(self, sciezka))
    }

    fn dopisz(&self, sciezka: &str, bajty: &[u8]) -> io::Result<()> {
        let mut plik = OpenOptions::new()
            .create(true)
            .append(true)
            .open(pelna(self, sciezka))?;
        plik.write_all(bajty)?;
        plik.sync_data()
    }

    /// Przez plik tymczasowy obok i zmianę nazwy, żeby Syncthing nigdy nie złapał pół pliku.
    fn zapisz(&self, sciezka: &str, bajty: &[u8]) -> io::Result<()> {
        let cel = pelna(self, sciezka);
        let nazwa = cel
            .file_name()
            .and_then(|nazwa| nazwa.to_str())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, sciezka.to_string()))?;
        let tymczasowy = cel.with_file_name(format!(".{nazwa}.zapis.tmp"));
        let zapis = (|| {
            let mut plik = fs::File::create(&tymczasowy)?;
            plik.write_all(bajty)?;
            plik.sync_all()?;
            fs::rename(&tymczasowy, &cel)
        })();
        if zapis.is_err() {
            let _ = fs::remove_file(&tymczasowy);
        }
        zapis
    }

    fn utworz_folder(&self, sciezka: &str) -> io::Result<()> {
        fs::create_dir_all(pelna(self, sciezka))
    }

    fn usun(&self, sciezka: &str) -> io::Result<()> {
        let cel = pelna(self, sciezka);
        if cel.is_dir() {
            fs::remove_dir_all(cel)
        } else {
            fs::remove_file(cel)
        }
    }

    fn zmien_nazwe(&self, sciezka: &str, nowa_nazwa: &str) -> io::Result<()> {
        let stara = pelna(self, sciezka);
        let nowa = stara.with_file_name(nowa_nazwa);
        fs::rename(stara, nowa)
    }

    fn przenies(&self, sciezka: &str, do_folderu: &str) -> io::Result<()> {
        let stary = pelna(self, sciezka);
        let nazwa = stary
            .file_name()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, sciezka.to_string()))?;
        let nowy = pelna(self, do_folderu).join(nazwa);
        if nowy.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                nowy.display().to_string(),
            ));
        }
        fs::rename(stary, nowy)
    }
}

impl Folder for PathBuf {
    fn dostepny(&self) -> bool {
        self.as_path().dostepny()
    }
    fn lista(&self, sciezka: &str) -> io::Result<Vec<Pozycja>> {
        self.as_path().lista(sciezka)
    }
    fn czytaj(&self, sciezka: &str) -> io::Result<Vec<u8>> {
        self.as_path().czytaj(sciezka)
    }
    fn dopisz(&self, sciezka: &str, bajty: &[u8]) -> io::Result<()> {
        self.as_path().dopisz(sciezka, bajty)
    }
    fn zapisz(&self, sciezka: &str, bajty: &[u8]) -> io::Result<()> {
        self.as_path().zapisz(sciezka, bajty)
    }
    fn utworz_folder(&self, sciezka: &str) -> io::Result<()> {
        self.as_path().utworz_folder(sciezka)
    }
    fn usun(&self, sciezka: &str) -> io::Result<()> {
        self.as_path().usun(sciezka)
    }
    fn zmien_nazwe(&self, sciezka: &str, nowa_nazwa: &str) -> io::Result<()> {
        self.as_path().zmien_nazwe(sciezka, nowa_nazwa)
    }
    fn przenies(&self, sciezka: &str, do_folderu: &str) -> io::Result<()> {
        self.as_path().przenies(sciezka, do_folderu)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Tymczasowy(PathBuf);

    impl Drop for Tymczasowy {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn operacje_na_folderze_dysku() {
        let folder =
            Tymczasowy(std::env::temp_dir().join(format!("budzet-folder-{}", std::process::id())));
        let _ = fs::remove_dir_all(&folder.0);
        fs::create_dir_all(&folder.0).unwrap();
        let f: &dyn Folder = &folder.0;

        f.dopisz("a.txt", b"raz\n").unwrap();
        f.dopisz("a.txt", b"dwa\n").unwrap();
        assert_eq!(f.czytaj("a.txt").unwrap(), b"raz\ndwa\n");
        assert_eq!(
            f.czytaj("brak.txt").unwrap_err().kind(),
            io::ErrorKind::NotFound
        );

        f.utworz_folder("Kopie/.dzien.tmp").unwrap();
        f.dopisz("Kopie/.dzien.tmp/a.txt", b"x").unwrap();
        f.zmien_nazwe("Kopie/.dzien.tmp", "dzien").unwrap();
        assert_eq!(f.czytaj("Kopie/dzien/a.txt").unwrap(), b"x");

        let mut lista = f.lista("").unwrap();
        lista.sort();
        assert_eq!(
            lista,
            vec![
                Pozycja {
                    nazwa: "Kopie".into(),
                    folder: true
                },
                Pozycja {
                    nazwa: "a.txt".into(),
                    folder: false
                },
            ]
        );

        f.zapisz("a.txt", b"nowa tresc\n").unwrap();
        assert_eq!(f.czytaj("a.txt").unwrap(), b"nowa tresc\n");
        f.zapisz("Kopie/b.txt", b"b").unwrap();
        assert_eq!(f.czytaj("Kopie/b.txt").unwrap(), b"b");
        // Zapis przez plik tymczasowy nie zostawia go obok.
        assert_eq!(f.lista("").unwrap().len(), 2);
        assert_eq!(f.lista("Kopie").unwrap().len(), 2);

        // Przeniesienie do podfolderu; zajęta nazwa – błąd i nic się nie rusza.
        f.utworz_folder("Wyciągi/Wczytane").unwrap();
        f.zapisz("Wyciągi/lista.csv", &[0xb3, b'x']).unwrap();
        assert_eq!(f.czytaj_bajty("Wyciągi/lista.csv").unwrap(), [0xb3, b'x']);
        f.przenies("Wyciągi/lista.csv", "Wyciągi/Wczytane").unwrap();
        assert_eq!(
            f.czytaj("Wyciągi/Wczytane/lista.csv").unwrap(),
            [0xb3, b'x']
        );
        f.zapisz("Wyciągi/lista.csv", b"inny").unwrap();
        assert_eq!(
            f.przenies("Wyciągi/lista.csv", "Wyciągi/Wczytane")
                .unwrap_err()
                .kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(f.czytaj("Wyciągi/lista.csv").unwrap(), b"inny");
        assert_eq!(
            f.czytaj("Wyciągi/Wczytane/lista.csv").unwrap(),
            [0xb3, b'x']
        );
        f.usun("Wyciągi").unwrap();

        f.usun("Kopie").unwrap();
        f.usun("a.txt").unwrap();
        assert!(f.lista("").unwrap().is_empty());
        assert!(f.dostepny());
    }
}
