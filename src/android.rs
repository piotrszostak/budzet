//! Android przez JNI: systemowe okno wyboru folderu i pliki w wybranym folderze
//! (kod Kotlina w `android/`, dołączany do APK przez dx) oraz folder danych aplikacji.
//! Błąd w Javie (wyjątek) jest czyszczony i daje `None`, żeby nie wywrócić aplikacji.

use std::io;
use std::path::PathBuf;

use budzet::folder::{Folder, Pozycja};
use dioxus::prelude::manganis::android::with_activity;
use dioxus::prelude::manganis::jni::JNIEnv;
use dioxus::prelude::manganis::jni::objects::{JClass, JObject, JValue};

/// Dołącza moduł Gradle z `android/` do APK (dx szuka tych metadanych w programie).
#[allow(dead_code)]
mod wtyczka {
    #[manganis::ffi("/android")]
    extern "Kotlin" {
        pub type FolderAndroida;
    }
}

const KLASA: &str = "pl.budzet.folder.FolderAndroida";
const KLASA_PLIKU: &str = "pl.budzet.folder.PlikAndroida";

fn wyczysc_wyjatek(env: &mut JNIEnv<'_>) {
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
}

/// `with_activity`, po którym nigdy nie zostaje oczekujący wyjątek Javy – także gdy
/// operacja przerwała się w połowie na `?` (inaczej kolejne wywołanie JNI wywraca aplikację).
fn z_aktywnoscia<R>(
    operacja: impl FnOnce(&mut JNIEnv<'_>, &JObject<'_>) -> Option<R>,
) -> Option<R> {
    with_activity(|env, aktywnosc| {
        let wynik = operacja(env, aktywnosc);
        wyczysc_wyjatek(env);
        wynik
    })
}

/// Woła `FolderAndroida.<metoda>(kontekst, teksty…)`, która zwraca tekst albo `null`.
/// `None` – nie udało się wywołać; `Some(None)` – Kotlin zwrócił `null`.
fn wywolaj(metoda: &str, teksty: &[&str]) -> Option<Option<String>> {
    wywolaj_w(KLASA, metoda, teksty)
}

/// Jak [`wywolaj`], dla dowolnej klasy z modułu `android/`.
fn wywolaj_w(klasa: &str, metoda: &str, teksty: &[&str]) -> Option<Option<String>> {
    z_aktywnoscia(|env, aktywnosc| {
        // Klasa z modułu aplikacji: przez loader aplikacji (`find_class` z wątku Rusta jej nie widzi).
        let nazwa = env.new_string(klasa).ok()?;
        let klasa = env
            .call_method(
                aktywnosc,
                "getAppClass",
                "(Ljava/lang/String;)Ljava/lang/Class;",
                &[JValue::Object(&nazwa)],
            )
            .ok()?
            .l()
            .ok()?;
        let klasa = JClass::from(klasa);
        let mut napisy: Vec<JObject<'_>> = Vec::new();
        for tekst in teksty {
            napisy.push(env.new_string(tekst).ok()?.into());
        }
        let wartosci: Vec<JValue<'_, '_>> = std::iter::once(JValue::Object(aktywnosc))
            .chain(napisy.iter().map(JValue::Object))
            .collect();
        let sygnatura = format!(
            "(Landroid/content/Context;{})Ljava/lang/String;",
            "Ljava/lang/String;".repeat(teksty.len())
        );
        let wynik = env
            .call_static_method(&klasa, metoda, &sygnatura, &wartosci)
            .ok()?
            .l()
            .ok()?;
        if wynik.is_null() {
            return Some(None);
        }
        let tekst: String = env.get_string(&wynik.into()).ok()?.into();
        Some(Some(tekst))
    })
}

/// Otwiera systemowe okno wyboru folderu; wybór odbiera [`odbierz_wybor`].
pub fn otworz_okno_wyboru() {
    let _ = wywolaj("otworzWybor", &[]);
}

/// Adres folderu wybranego w systemowym oknie (raz po wyborze, potem `None`).
pub fn odbierz_wybor() -> Option<String> {
    wywolaj("odbierzWybor", &[]).flatten()
}

/// Nazwa wybranego folderu do pokazania na ekranie.
pub fn nazwa_folderu(adres: &str) -> Option<String> {
    wywolaj("nazwa", &[adres]).flatten()
}

/// Plik spoza folderu budżetu (okno wyboru pliku albo „Udostępnij”).
pub enum PlikZAndroida {
    /// Okno zamknięte bez wyboru.
    Anulowany,
    Blad(String),
    Plik {
        nazwa: String,
        bajty: Vec<u8>,
    },
}

/// Otwiera systemowe okno wyboru pliku; wynik odbiera [`odbierz_wybrany_plik`].
pub fn otworz_wybor_pliku() {
    let _ = wywolaj_w(KLASA_PLIKU, "otworzWyborPliku", &[]);
}

/// Wynik okna wyboru pliku (raz, potem `None`).
pub fn odbierz_wybrany_plik() -> Option<PlikZAndroida> {
    wywolaj_w(KLASA_PLIKU, "odbierzWybrany", &[])
        .flatten()
        .map(|tekst| plik_z_tekstu(&tekst))
}

/// Plik z „Udostępnij → Budżet”, czekający na ekran główny (raz, potem `None`).
pub fn odbierz_udostepniony() -> Option<PlikZAndroida> {
    wywolaj_w(KLASA_PLIKU, "odbierzUdostepniony", &[])
        .flatten()
        .map(|tekst| plik_z_tekstu(&tekst))
}

/// `"-"` – anulowany, `"!…"` – błąd, `"+nazwa\nBase64"` – plik (format z `PlikAndroida.kt`).
fn plik_z_tekstu(tekst: &str) -> PlikZAndroida {
    if tekst == "-" {
        return PlikZAndroida::Anulowany;
    }
    let Some(tresc) = tekst.strip_prefix('+') else {
        return PlikZAndroida::Blad(tekst.trim_start_matches('!').to_string());
    };
    let (nazwa, base64) = tresc.split_once('\n').unwrap_or(("", tresc));
    match budzet::base64::z_base64(base64) {
        Some(bajty) => PlikZAndroida::Plik {
            nazwa: nazwa.to_string(),
            bajty,
        },
        None => PlikZAndroida::Blad("zły Base64 z Androida".to_string()),
    }
}

/// Folder wybrany w systemowym oknie; adres `content://…` z trwałym prawem dostępu.
pub struct FolderAndroida {
    adres: String,
}

impl FolderAndroida {
    pub fn new(adres: &str) -> Self {
        Self {
            adres: adres.to_string(),
        }
    }

    fn odczyt(&self, metoda: &str, sciezka: &str) -> io::Result<String> {
        match wywolaj(metoda, &[&self.adres, sciezka]) {
            Some(Some(tekst)) => match tekst.strip_prefix('+') {
                Some(tresc) => Ok(tresc.to_string()),
                None => Err(blad(&tekst)),
            },
            Some(None) => Err(io::Error::new(io::ErrorKind::NotFound, sciezka.to_string())),
            None => Err(blad("!wywołanie Androida się nie udało")),
        }
    }

    fn zmiana(&self, metoda: &str, teksty: &[&str]) -> io::Result<()> {
        let mut argumenty = vec![self.adres.as_str()];
        argumenty.extend_from_slice(teksty);
        match wywolaj(metoda, &argumenty) {
            Some(None) => Ok(()),
            Some(Some(tekst)) => Err(blad(&tekst)),
            None => Err(blad("!wywołanie Androida się nie udało")),
        }
    }
}

/// Początek błędu `przenies` z Kotlina (po zdjęciu „!”), gdy w folderze docelowym
/// jest już plik o tej nazwie.
const ZAJETE: &str = "zajęte: ";

fn blad(tekst: &str) -> io::Error {
    io::Error::other(tekst.trim_start_matches('!').to_string())
}

impl Folder for FolderAndroida {
    fn dostepny(&self) -> bool {
        self.adres.starts_with("content://")
            && wywolaj("dostepny", &[&self.adres]).flatten().is_some()
    }

    fn lista(&self, sciezka: &str) -> io::Result<Vec<Pozycja>> {
        let tekst = self.odczyt("lista", sciezka)?;
        Ok(tekst
            .lines()
            .filter_map(|linijka| {
                let (rodzaj, nazwa) = linijka.split_once(' ')?;
                Some(Pozycja {
                    nazwa: nazwa.to_string(),
                    folder: rodzaj == "d",
                })
            })
            .collect())
    }

    fn czytaj(&self, sciezka: &str) -> io::Result<Vec<u8>> {
        self.odczyt("czytaj", sciezka).map(String::into_bytes)
    }

    fn czytaj_bajty(&self, sciezka: &str) -> io::Result<Vec<u8>> {
        let tekst = self.odczyt("czytajBajty", sciezka)?;
        budzet::base64::z_base64(&tekst).ok_or_else(|| blad("!zły Base64 z Androida"))
    }

    fn dopisz(&self, sciezka: &str, bajty: &[u8]) -> io::Result<()> {
        self.zmiana("dopisz", &[sciezka, &String::from_utf8_lossy(bajty)])
    }

    /// SAF nie podmienia pliku zmianą nazwy, a nadpisanie w miejscu przerwane w połowie
    /// zostawia ucięty plik – więc przez pełną kopię obok (`zapis_przez_kopie`).
    fn zapisz(&self, sciezka: &str, bajty: &[u8]) -> io::Result<()> {
        budzet::zapis_przez_kopie::zapisz_przez_kopie(self, sciezka, bajty)
    }

    /// Dokładne bajty (Base64), żeby plik z banku w cp1250 nie przeszedł przez tekst UTF-8.
    fn nadpisz(&self, sciezka: &str, bajty: &[u8]) -> io::Result<()> {
        self.zmiana("zapiszBajty", &[sciezka, &budzet::base64::do_base64(bajty)])
    }

    fn utworz_folder(&self, sciezka: &str) -> io::Result<()> {
        self.zmiana("utworzFolder", &[sciezka])
    }

    fn usun(&self, sciezka: &str) -> io::Result<()> {
        self.zmiana("usun", &[sciezka])
    }

    fn zmien_nazwe(&self, sciezka: &str, nowa_nazwa: &str) -> io::Result<()> {
        self.zmiana("zmienNazwe", &[sciezka, nowa_nazwa])
    }

    fn przenies(&self, sciezka: &str, do_folderu: &str) -> io::Result<()> {
        match self.zmiana("przenies", &[sciezka, do_folderu]) {
            Err(e) if e.to_string().starts_with(ZAJETE) => {
                Err(io::Error::new(io::ErrorKind::AlreadyExists, e.to_string()))
            }
            wynik => wynik,
        }
    }
}

/// Prywatny folder aplikacji (`Context.getFilesDir()`), na ustawienia urządzenia.
pub fn folder_aplikacji() -> Option<PathBuf> {
    z_aktywnoscia(|env, aktywnosc| {
        let plik = env
            .call_method(aktywnosc, "getFilesDir", "()Ljava/io/File;", &[])
            .ok()?
            .l()
            .ok()?;
        let sciezka = env
            .call_method(&plik, "getAbsolutePath", "()Ljava/lang/String;", &[])
            .ok()?
            .l()
            .ok()?;
        let sciezka: String = env.get_string(&sciezka.into()).ok()?.into();
        Some(PathBuf::from(sciezka))
    })
}
