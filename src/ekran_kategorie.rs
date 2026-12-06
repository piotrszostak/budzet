//! Panel jednej kategorii (nowej albo zmienianej): nazwa, kolor i ikona.

use budzet::zestaw_kategorii::{
    BladNazwy, IKONY, KOLORY, NAJDLUZSZA_NAZWA, OpisKategorii, ikona_svg,
};
use dioxus::prelude::*;

use crate::chowanie::klasa;
use crate::pastylka::{ZestawKategorii, zmienne_koloru};

/// Nazwa, ikona i kolor do zapisania.
#[derive(Debug, Clone, PartialEq)]
pub struct NowyOpis {
    pub nazwa: String,
    pub ikona: String,
    pub kolor: String,
}

/// Panel od dołu nad bieżącym panelem: podgląd pastylki, nazwa, kolory i ikony.
/// `opis` – zmieniana kategoria; bez niego to nowa kategoria.
#[component]
pub fn PanelKategorii(
    /// Panel właśnie się chowa (animacja).
    zamyka: bool,
    opis: Option<OpisKategorii>,
    on_zapisz: EventHandler<NowyOpis>,
    /// „Usuń” – tylko przy zmienianej kategorii.
    on_usun: Option<EventHandler<()>>,
    on_zamknij: EventHandler<()>,
) -> Element {
    let zestaw = use_context::<ZestawKategorii>();
    let nowa = opis.is_none();
    let id = opis.as_ref().map(|opis| opis.id.clone());
    let mut nazwa = use_signal({
        let opis = opis.clone();
        move || opis.map(|opis| opis.nazwa).unwrap_or_default()
    });
    let mut kolor = use_signal({
        let opis = opis.clone();
        move || match opis {
            Some(opis) => opis.kolor,
            None => pierwszy_wolny(&zestaw.peek().lista(), |opis| &opis.kolor, &KOLORY),
        }
    });
    let mut ikona = use_signal({
        let opis = opis.clone();
        move || match opis {
            Some(opis) => opis.ikona,
            None => {
                let ikony: Vec<&str> = IKONY.iter().map(|(nazwa, _)| *nazwa).collect();
                pierwszy_wolny(&zestaw.peek().lista(), |opis| &opis.ikona, &ikony)
            }
        }
    });
    let sprawdzona = zestaw.read().sprawdz_nazwe(&nazwa.read(), id.as_deref());
    let zapisz = use_callback(move |_: ()| {
        if let Ok(nazwa) = zestaw.peek().sprawdz_nazwe(&nazwa.peek(), id.as_deref()) {
            on_zapisz.call(NowyOpis {
                nazwa,
                ikona: ikona.peek().clone(),
                kolor: kolor.peek().clone(),
            });
        }
    });
    let komunikat = match sprawdzona {
        Err(BladNazwy::Zajeta) => Some("Taka kategoria już jest".to_string()),
        Err(BladNazwy::ZaDluga) => Some(format!("Najwyżej {NAJDLUZSZA_NAZWA} znaków")),
        Err(BladNazwy::Pusta) | Ok(_) => None,
    };
    let tytul = if nowa { "Nowa kategoria" } else { "Kategoria" };
    let podglad = match nazwa.read().trim() {
        "" => "Nazwa".to_string(),
        tekst => tekst.to_string(),
    };
    rsx! {
        div {
            class: klasa("panel panel-kategorii", zamyka),
            role: "dialog",
            "aria-label": tytul,
            onkeydown: move |zdarzenie| {
                if zdarzenie.key() == Key::Escape {
                    on_zamknij.call(());
                }
            },
            div { class: "uchwyt" }
            div { class: "kat-gora",
                h4 { {tytul} }
                span { class: "pastylka", style: zmienne_koloru(&kolor.read()), "aria-hidden": "true",
                    span { class: "ik", dangerous_inner_html: ikona_svg(&ikona.read()) }
                    "{podglad}"
                }
            }
            input {
                class: "pole",
                placeholder: "Nazwa kategorii",
                "aria-label": "Nazwa kategorii",
                autocomplete: "off",
                "enterkeyhint": "done",
                value: "{nazwa}",
                onmounted: move |zdarzenie| async move {
                    if nowa {
                        let _ = zdarzenie.set_focus(true).await;
                    }
                },
                oninput: move |zdarzenie| nazwa.set(zdarzenie.value()),
                onkeydown: move |zdarzenie| {
                    if zdarzenie.key() == Key::Enter {
                        zapisz.call(());
                    }
                },
            }
            if let Some(komunikat) = komunikat {
                div { class: "blad kat-blad", "{komunikat}" }
            }
            div { class: "kat-kolory", role: "group", "aria-label": "Kolor",
                for nazwa_koloru in KOLORY {
                    button {
                        key: "{nazwa_koloru}",
                        class: "kat-kolor",
                        style: zmienne_koloru(nazwa_koloru),
                        "aria-label": "{nazwa_koloru}",
                        "aria-pressed": if *kolor.read() == nazwa_koloru { "true" } else { "false" },
                        onmousedown: |zdarzenie| zdarzenie.prevent_default(),
                        onclick: move |_| kolor.set(nazwa_koloru.to_string()),
                    }
                }
            }
            div { class: "kat-ikony", role: "group", "aria-label": "Ikona",
                for (nazwa_ikony, svg) in IKONY {
                    button {
                        key: "{nazwa_ikony}",
                        class: "kat-ikona",
                        style: zmienne_koloru(&kolor.read()),
                        "aria-label": "{nazwa_ikony}",
                        "aria-pressed": if *ikona.read() == nazwa_ikony { "true" } else { "false" },
                        onmousedown: |zdarzenie| zdarzenie.prevent_default(),
                        onclick: move |_| ikona.set(nazwa_ikony.to_string()),
                        span { class: "ik", "aria-hidden": "true", dangerous_inner_html: svg }
                    }
                }
            }
            div { class: "przyciski-wpisu",
                if let Some(on_usun) = on_usun {
                    button {
                        class: "usun-wpis",
                        onmousedown: |zdarzenie| zdarzenie.prevent_default(),
                        onclick: move |_| on_usun.call(()),
                        "Usuń"
                    }
                }
                button {
                    class: "zapisz-wpis",
                    disabled: sprawdzona.is_err(),
                    onmousedown: |zdarzenie| zdarzenie.prevent_default(),
                    onclick: move |_| zapisz.call(()),
                    "Zapisz"
                }
            }
        }
    }
}

/// Pierwsza wartość z `wybor`, której nie ma jeszcze żadna kategoria (inaczej pierwsza z listy).
fn pierwszy_wolny(
    kategorie: &[OpisKategorii],
    pole: impl Fn(&OpisKategorii) -> &String,
    wybor: &[&str],
) -> String {
    wybor
        .iter()
        .find(|kandydat| !kategorie.iter().any(|opis| pole(opis) == *kandydat))
        .or(wybor.first())
        .map(|kandydat| kandydat.to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use budzet::zestaw_kategorii::Kategorie;

    #[test]
    fn nowa_kategoria_dostaje_kolor_i_ikone_jeszcze_niezajete() {
        let lista = Kategorie::default().lista();
        assert_eq!(
            pierwszy_wolny(&lista, |opis| &opis.kolor, &KOLORY),
            "turkus"
        );
        let ikony: Vec<&str> = IKONY.iter().map(|(nazwa, _)| *nazwa).collect();
        assert_eq!(
            pierwszy_wolny(&lista, |opis| &opis.ikona, &ikony),
            "fork-knife"
        );
    }

    #[test]
    fn gdy_wszystko_zajete_pierwszy_z_wyboru() {
        let lista = Kategorie::default().lista();
        assert_eq!(
            pierwszy_wolny(&lista, |opis| &opis.kolor, &["zielony", "szary"]),
            "zielony"
        );
    }
}
