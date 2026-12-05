//! Przegląd możliwych dubli: pasek „N możliwe duble · Przejrzyj” nad listą wpisów
//! i panel od dołu z jedną parą naraz („Ten sam” / „Różne”, licznik, „Cofnij”).

use budzet::data::Data;
use budzet::duble::MozliwyDubel;
use budzet::podsumowanie::zapis_kwoty_wiersza;
use budzet::scalanie::ZapisanyWpis;
use budzet::wczytanie_wyciagu::{komentarz_z_notatki, opis_z_banku};
use dioxus::prelude::*;

use crate::chowanie::klasa;
use crate::ekran_glowny::{etykieta_dnia, odmiana};
use crate::pastylka::Pastylka;

/// „1 możliwy dubel”, „3 możliwe duble”, „5 możliwych dubli”.
pub fn tekst_paska_dubli(liczba: usize) -> String {
    format!(
        "{liczba} {} {}",
        odmiana(liczba, "możliwy", "możliwe", "możliwych"),
        odmiana(liczba, "dubel", "duble", "dubli")
    )
}

/// Para pokazana w panelu: ta po „Cofnij” (jeśli dalej czeka), inaczej pierwsza z listy.
pub fn biezaca_para(
    duble: &[MozliwyDubel],
    po_cofnieciu: Option<&MozliwyDubel>,
) -> Option<MozliwyDubel> {
    po_cofnieciu
        .filter(|para| duble.contains(para))
        .or(duble.first())
        .cloned()
}

#[component]
pub fn PasekDubli(liczba: usize, on_przejrzyj: EventHandler<()>) -> Element {
    rsx! {
        button { class: "pasek-dubli", onclick: move |_| on_przejrzyj.call(()),
            span { {tekst_paska_dubli(liczba)} }
            span { class: "pasek-dubli-akcja", "Przejrzyj ›" }
        }
    }
}

#[component]
pub fn PanelDubli(
    /// Panel właśnie się chowa (animacja).
    zamyka: bool,
    /// Ręczny wpis i wpis z wyciągu; `None` – wszystko przejrzane.
    para: Option<(ZapisanyWpis, ZapisanyWpis)>,
    /// Numer pary od 1 i ile ich razem w tym przeglądzie.
    numer: usize,
    razem: usize,
    mozna_cofnac: bool,
    dzisiaj: Data,
    on_ten_sam: EventHandler<()>,
    on_rozne: EventHandler<()>,
    on_cofnij: EventHandler<()>,
    on_zamknij: EventHandler<()>,
) -> Element {
    rsx! {
        div {
            class: klasa("panel panel-dubli", zamyka),
            role: "dialog",
            "aria-label": "Możliwe duble",
            tabindex: "-1",
            onmounted: move |zdarzenie| async move {
                let _ = zdarzenie.set_focus(true).await;
            },
            onkeydown: move |zdarzenie| {
                if zdarzenie.key() == Key::Escape {
                    on_zamknij.call(());
                }
            },
            div { class: "uchwyt" }
            h4 { class: "dubel-gora",
                match &para {
                    Some(_) => rsx! {
                        span { "Możliwy dubel" }
                        span { class: "liczba dubel-licznik", "{numer} z {razem}" }
                    },
                    None => rsx! { span { "Wszystko przejrzane" } },
                }
                if mozna_cofnac {
                    button { class: "dubel-cofnij", onclick: move |_| on_cofnij.call(()), "Cofnij" }
                }
            }
            match &para {
                Some((reczny, z_wyciagu)) => rsx! {
                    RamkaWpisu { etykieta: "Wpisane ręcznie", zapisany: reczny.clone(), dzisiaj }
                    RamkaWpisu { etykieta: "Z banku", zapisany: z_wyciagu.clone(), dzisiaj }
                    p { class: "wskazowka",
                        "„Ten sam” zostawi jeden wpis: kwota i data z banku, nazwa, kategoria i komentarz z ręcznego."
                    }
                    div { class: "dubel-przyciski",
                        button { class: "dubel-rozne", onclick: move |_| on_rozne.call(()), "Różne" }
                        button { class: "zapisz-wpis dubel-ten-sam", onclick: move |_| on_ten_sam.call(()), "Ten sam" }
                    }
                },
                None => rsx! {
                    button { class: "zapisz-wpis", onclick: move |_| on_zamknij.call(()), "Zamknij" }
                },
            }
        }
    }
}

/// Wpis w ramce, bez edycji: podpis (pusty – bez podpisu), wiersz jak na liście (nazwa,
/// kategoria, dzień, kwota), komentarz i opis z banku. Strona pary dubli i szczegóły wydatku.
#[component]
pub fn RamkaWpisu(etykieta: &'static str, zapisany: ZapisanyWpis, dzisiaj: Data) -> Element {
    let z_wyciagu = zapisany.wyciag.is_some();
    let notatka = zapisany.notatka.as_deref();
    let komentarz = notatka.and_then(|notatka| komentarz_z_notatki(notatka, z_wyciagu));
    let opis_banku = notatka.filter(|_| z_wyciagu).map(opis_z_banku);
    let wpis = &zapisany.wpis;
    rsx! {
        section { class: "dubel-strona",
            if !etykieta.is_empty() {
                div { class: "dubel-etykieta", "{etykieta}" }
            }
            div { class: "wpis",
                div { class: "opis",
                    div { class: "nazwa", "{wpis.nazwa}" }
                    div { class: "dubel-szczegoly",
                        Pastylka { kategoria: wpis.kategoria.clone() }
                        span { {etykieta_dnia(wpis.data, dzisiaj)} }
                    }
                }
                div { class: "kwota", {zapis_kwoty_wiersza(wpis.kwota_zl)} }
            }
            if let Some(komentarz) = komentarz {
                p { class: "notatka dubel-notatka", "{komentarz}" }
            }
            if let Some(opis) = opis_banku {
                p { class: "notatka dubel-notatka", "{opis}" }
            }
        }
    }
}

/// Szczegóły wydatku dotkniętego w „Największych wydatkach” albo w panelu dnia; bez edycji.
#[component]
pub fn PanelSzczegolow(
    /// Panel właśnie się chowa (animacja).
    zamyka: bool,
    zapisany: ZapisanyWpis,
    dzisiaj: Data,
    on_zamknij: EventHandler<()>,
) -> Element {
    rsx! {
        div {
            class: klasa("panel panel-szczegolow", zamyka),
            role: "dialog",
            "aria-label": "Szczegóły wydatku",
            tabindex: "-1",
            onmounted: move |zdarzenie| async move {
                let _ = zdarzenie.set_focus(true).await;
            },
            onkeydown: move |zdarzenie| {
                if zdarzenie.key() == Key::Escape {
                    on_zamknij.call(());
                }
            },
            div { class: "uchwyt" }
            RamkaWpisu { etykieta: "", zapisany, dzisiaj }
            button { class: "zapisz-wpis", onclick: move |_| on_zamknij.call(()), "Zamknij" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn para(reczny: &str, z_wyciagu: &str) -> MozliwyDubel {
        MozliwyDubel {
            reczny: reczny.into(),
            z_wyciagu: z_wyciagu.into(),
        }
    }

    #[test]
    fn tekst_paska_z_odmiana() {
        assert_eq!(tekst_paska_dubli(1), "1 możliwy dubel");
        assert_eq!(tekst_paska_dubli(3), "3 możliwe duble");
        assert_eq!(tekst_paska_dubli(5), "5 możliwych dubli");
        assert_eq!(tekst_paska_dubli(22), "22 możliwe duble");
    }

    #[test]
    fn po_cofnieciu_wraca_cofnieta_para_inaczej_pierwsza() {
        let duble = [para("r1", "b1"), para("r2", "b2")];
        assert_eq!(biezaca_para(&duble, None), Some(para("r1", "b1")));
        assert_eq!(
            biezaca_para(&duble, Some(&para("r2", "b2"))),
            Some(para("r2", "b2"))
        );
        // Cofnięta para, której już nie ma (np. wpis usunięty na innym urządzeniu).
        assert_eq!(
            biezaca_para(&duble, Some(&para("r9", "b9"))),
            Some(para("r1", "b1"))
        );
        assert_eq!(biezaca_para(&[], None), None);
    }
}
