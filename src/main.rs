#[cfg(target_os = "android")]
mod android;
mod chowanie;
mod ekran_duble;
mod ekran_folderu;
mod ekran_glowny;
mod ekran_kategorie;
mod ekran_limity;
mod ekran_podsumowanie;
mod ekran_wykresy;
mod ekran_zaznaczanie;
mod pastylka;
mod sciaganie;
#[cfg(target_os = "android")]
mod wstecz;

use std::path::PathBuf;
use std::rc::Rc;

use budzet::folder::Folder;

use budzet::data::Data;
use budzet::ustawienia::Ustawienia;
use dioxus::prelude::*;

const STYL: &str = include_str!("styl.css");
const STYL_PODSUMOWANIA: &str = include_str!("styl_podsumowanie.css");
const STYL_LIMITOW: &str = include_str!("styl_limity.css");
const STYL_WYKRESOW: &str = include_str!("styl_wykresy.css");
const STYL_DUBLI: &str = include_str!("styl_duble.css");
const STYL_KATEGORII: &str = include_str!("styl_kategorie.css");
/// Inter 5.3.0 (licencja OFL, `czcionki/LICENSE`): podstawowa łacina i łacina rozszerzona (polskie litery, „ƶ”).
const INTER_LACINA: &[u8] = include_bytes!("czcionki/inter-latin-wght-normal.woff2");
const INTER_LACINA_ROZSZERZONA: &[u8] =
    include_bytes!("czcionki/inter-latin-ext-wght-normal.woff2");

fn main() {
    // Style wprost w `<head>` strony startowej: `document::Style` dokleja je skryptem dopiero
    // po pierwszym wyświetleniu, więc na telefonie mignęła strona bez stylów.
    // Czcionka jako dane w stylu: działa bez sieci i bez ścieżek do plików na obu systemach.
    let czcionki = format!(
        "{}{}",
        czcionka(INTER_LACINA, ZAKRES_LACINY),
        czcionka(INTER_LACINA_ROZSZERZONA, ZAKRES_LACINY_ROZSZERZONEJ)
    );
    let style_w_naglowku = format!(
        "<style>{czcionki}</style><style>{STYL}</style><style>{STYL_PODSUMOWANIA}</style>\
         <style>{STYL_LIMITOW}</style><style>{STYL_WYKRESOW}</style><style>{STYL_DUBLI}</style>\
         <style>{STYL_KATEGORII}</style>"
    );
    #[cfg(feature = "desktop")]
    let konfiguracja = dioxus::desktop::Config::new()
        // Na Linuksie Dioxus domyślnie dokleja menu „Window / Edit”, którego apka nie używa.
        .with_menu(None)
        .with_custom_head(style_w_naglowku);
    #[cfg(all(feature = "mobile", not(feature = "desktop")))]
    let konfiguracja = dioxus::mobile::Config::new().with_custom_head(style_w_naglowku);
    dioxus::LaunchBuilder::new()
        .with_cfg(konfiguracja)
        .launch(App);
}

/// Zakresy znaków jak w paczce `@fontsource-variable/inter` (plik `wght.css`).
const ZAKRES_LACINY: &str = "U+0000-00FF,U+0131,U+0152-0153,U+02BB-02BC,U+02C6,U+02DA,U+02DC,U+0304,U+0308,U+0329,U+2000-206F,U+20AC,U+2122,U+2191,U+2193,U+2212,U+2215,U+FEFF,U+FFFD";
const ZAKRES_LACINY_ROZSZERZONEJ: &str = "U+0100-02BA,U+02BD-02C5,U+02C7-02CC,U+02CE-02D7,U+02DD-02FF,U+0304,U+0308,U+0329,U+1D00-1DBF,U+1E00-1E9F,U+1EF2-1EFF,U+2020,U+20A0-20AB,U+20AD-20C0,U+2113,U+2C60-2C7F,U+A720-A7FF";

fn czcionka(plik: &[u8], zakres: &str) -> String {
    format!(
        "@font-face {{ font-family: 'Inter'; font-style: normal; font-weight: 100 900; font-display: block; \
         src: url(data:font/woff2;base64,{}) format('woff2'); unicode-range: {zakres}; }}",
        budzet::base64::do_base64(plik)
    )
}

#[component]
fn App() -> Element {
    let mut ustawienia =
        use_signal(|| Ustawienia::wczytaj(&sciezka_ustawien(), &domyslna_nazwa_urzadzenia()));
    let folder = ustawienia
        .read()
        .folder
        .clone()
        .filter(|folder| otworz_folder(folder).dostepny());
    let urzadzenie = ustawienia.read().urzadzenie.clone();
    rsx! {
        document::Title { "Budżet" }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1" }
        if let Some(folder) = folder {
            ekran_glowny::EkranGlowny { key: "{folder}", dzisiaj: dzisiaj(), folder, urzadzenie }
        } else {
            ekran_folderu::EkranFolderu {
                poprzedni: ustawienia.read().folder.as_deref().and_then(nazwa_do_pokazania),
                on_wybrany: move |folder: String| {
                    let mut nowe = ustawienia.peek().clone();
                    nowe.folder = Some(folder);
                    // Bez zapisanych ustawień przy następnym starcie znów zapytamy o folder.
                    let _ = nowe.zapisz(&sciezka_ustawien());
                    ustawienia.set(nowe);
                },
            }
        }
    }
}

/// Folder budżetu z ustawień: ścieżka na Linuksie, adres z systemowego okna wyboru na Androidzie.
pub fn otworz_folder(miejsce: &str) -> Rc<dyn Folder> {
    #[cfg(target_os = "android")]
    {
        Rc::new(android::FolderAndroida::new(miejsce))
    }
    #[cfg(not(target_os = "android"))]
    {
        Rc::new(PathBuf::from(miejsce))
    }
}

/// Jak pokazać poprzedni folder, gdy zniknął. Na Androidzie stara ścieżka sprzed systemowego
/// okna wyboru (np. `/storage/emulated/0`) nie jest błędem użytkownika – wtedy bez komunikatu.
fn nazwa_do_pokazania(miejsce: &str) -> Option<String> {
    #[cfg(target_os = "android")]
    {
        miejsce
            .starts_with("content://")
            .then(|| android::nazwa_folderu(miejsce).unwrap_or_else(|| "budżetu".to_string()))
    }
    #[cfg(not(target_os = "android"))]
    {
        Some(miejsce.to_string())
    }
}

/// Plik ustawień tego urządzenia (poza folderem Syncthinga).
fn sciezka_ustawien() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        android::folder_aplikacji()
            .unwrap_or_else(|| PathBuf::from("/data/data/pl.budzet.app/files"))
            .join("ustawienia.txt")
    }
    #[cfg(not(target_os = "android"))]
    {
        let konfiguracja = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|sciezka| sciezka.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|dom| PathBuf::from(dom).join(".config")))
            .unwrap_or_else(|| PathBuf::from("."));
        konfiguracja.join("budzet").join("ustawienia.txt")
    }
}

fn domyslna_nazwa_urzadzenia() -> String {
    #[cfg(target_os = "android")]
    {
        "telefon".to_string()
    }
    #[cfg(not(target_os = "android"))]
    {
        std::fs::read_to_string("/etc/hostname")
            .map(|nazwa| nazwa.trim().to_string())
            .ok()
            .filter(|nazwa| !nazwa.is_empty())
            .unwrap_or_else(|| "laptop".to_string())
    }
}

fn dzisiaj() -> Data {
    budzet::czas_lokalny::dzisiaj()
}
