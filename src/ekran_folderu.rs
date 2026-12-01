//! Pierwszy start (albo zniknięty folder): wybór folderu budżetu w Syncthingu.
//! Linux: systemowe okno wyboru albo lista folderów w aplikacji.
//! Android: systemowe okno wyboru folderu (bez zgody na dostęp do wszystkich plików).

#[cfg(not(target_os = "android"))]
use std::path::PathBuf;

use dioxus::prelude::*;

#[component]
pub fn EkranFolderu(poprzedni: Option<String>, on_wybrany: EventHandler<String>) -> Element {
    rsx! {
        div { class: "ekran-folderu",
            h1 { "aria-label": "budżet", "bu" span { class: "z-kreslone", "z" } "et" }
            if let Some(poprzedni) = &poprzedni {
                p { class: "blad",
                    "Nie ma dostępu do folderu {poprzedni}. Wskaż go ponownie albo wybierz inny."
                }
            }
            WyborFolderu { on_wybrany }
        }
    }
}

/// Android: przycisk otwiera systemowe okno wyboru folderu; wybór odbieramy po powrocie
/// do aplikacji (okno systemu przykrywa aplikację, a po jego zamknięciu wraca widoczność).
#[cfg(target_os = "android")]
#[component]
fn WyborFolderu(on_wybrany: EventHandler<String>) -> Element {
    use_hook(move || {
        let mut powroty = document::eval(
            r#"
            const wyslij = () => {
                dioxus.send(true);
                setTimeout(() => dioxus.send(true), 500);
            };
            document.addEventListener('visibilitychange', () => {
                if (document.visibilityState === 'visible') wyslij();
            });
            window.addEventListener('focus', wyslij);
            await new Promise(() => {});
            "#,
        );
        spawn(async move {
            while powroty.recv::<bool>().await.is_ok() {
                if let Some(adres) = crate::android::odbierz_wybor() {
                    on_wybrany.call(adres);
                }
            }
        });
    });
    rsx! {
        h2 { "Gdzie trzymać dane?" }
        p { "Wskaż folder Syncthinga, który widzi też drugie urządzenie, i potwierdź „Zezwól”." }
        button {
            class: "przycisk-folderu",
            onclick: move |_| crate::android::otworz_okno_wyboru(),
            "Wybierz folder"
        }
    }
}

/// Linux: okno wyboru folderu z systemu, a gdy go nie ma – lista w aplikacji od folderu domowego.
#[cfg(not(target_os = "android"))]
#[component]
fn WyborFolderu(on_wybrany: EventHandler<String>) -> Element {
    let mut blad = use_signal(|| None::<&'static str>);
    let mut przegladany = use_signal(|| None::<PathBuf>);
    let wybierz = move |folder: PathBuf| on_wybrany.call(folder.display().to_string());
    if let Some(folder) = przegladany() {
        return rsx! {
            ListaFolderow {
                folder,
                on_przejdz: move |folder| przegladany.set(Some(folder)),
                on_wybrany: wybierz,
            }
        };
    }
    let dom = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"));
    rsx! {
        h2 { "Gdzie trzymać dane?" }
        p { "Wskaż folder Syncthinga, który widzi też drugie urządzenie. Na drugim urządzeniu wybierz ten sam folder." }
        label { class: "przycisk-folderu",
            "Wybierz folder"
            input {
                r#type: "file",
                directory: true,
                onchange: move |zdarzenie| {
                    match zdarzenie.files().first().map(|plik| plik.path()) {
                        Some(folder) if folder.is_dir() => wybierz(folder),
                        _ => blad.set(Some("To nie jest folder – wybierz folder.")),
                    }
                },
            }
        }
        button {
            class: "przycisk-cichy",
            onclick: move |_| przegladany.set(Some(dom.clone())),
            "albo przeglądaj foldery tutaj"
        }
        if let Some(tresc) = blad() {
            p { class: "blad", "{tresc}" }
        }
    }
}

#[cfg(not(target_os = "android"))]
#[component]
fn ListaFolderow(
    folder: PathBuf,
    on_przejdz: EventHandler<PathBuf>,
    on_wybrany: EventHandler<PathBuf>,
) -> Element {
    let podfoldery = budzet::foldery::podfoldery(&folder);
    let wyzej = folder.parent().map(PathBuf::from);
    rsx! {
        h2 { "Wybierz folder" }
        p { class: "sciezka", "{folder.display()}" }
        div { class: "foldery",
            if let Some(wyzej) = wyzej {
                button { class: "folder wyzej", onclick: move |_| on_przejdz.call(wyzej.clone()), "‹ Wyżej" }
            }
            for nazwa in podfoldery {
                button {
                    key: "{nazwa}",
                    class: "folder",
                    onclick: {
                        let cel = folder.join(&nazwa);
                        move |_| on_przejdz.call(cel.clone())
                    },
                    "{nazwa}"
                }
            }
        }
        button {
            class: "przycisk-folderu",
            onclick: move |_| on_wybrany.call(folder.clone()),
            "Wybierz ten folder"
        }
    }
}
