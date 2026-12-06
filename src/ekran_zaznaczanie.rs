//! Zaznaczanie wpisów jak w poczcie: przytrzymanie wpisu (telefon) albo kratka przy wpisie
//! (komputer) zaznacza; górny pasek „✕ N zaznaczone · Usuń · Kategoria · Ten sam” zastępuje
//! wybór miesiąca.
//! W trybie zaznaczania dotknięcie wpisu zaznacza go albo odznacza zamiast otwierać.

use budzet::budzet::{DecyzjaDubla, ZmienioneKategorie};
use budzet::scalanie::ZapisanyWpis;
use budzet::zestaw_kategorii::OpisKategorii;
use dioxus::prelude::*;

use crate::chowanie::klasa;
use crate::ekran_glowny::odmiana;
use crate::pastylka::WyborKategorii;

/// Przytrzymanie wpisu palcem (0,45 s bez ruchu) zgłasza jego id; klik, który
/// przychodzi po puszczeniu palca, jest pomijany, żeby nie odznaczył wpisu od razu.
/// Android po ok. 0,5 s rozpoznaje własne przytrzymanie, przerywa dotyk (`pointercancel`)
/// i wysyła menu kontekstowe – to menu też zaznacza, jeśli licznik nie zdążył.
/// Myszą się nie przytrzymuje – na komputerze są kratki. Przesunięcie palca (przewijanie,
/// przesuwanie kart) anuluje. Do Rusta trafia tylko samo przytrzymanie, nie każdy ruch.
pub const PRZYTRZYMANIE: &str = r#"
    const CZAS = 450, TOLERANCJA = 10;
    // Wiersz pod palcem od pointerdown do końca dotyku (tylko dotyk, nie mysz).
    let start = null, licznik = 0, pominKlik = false, wyslany = false, wierszPalca = null;
    const anuluj = () => { clearTimeout(licznik); start = null; };
    const zaznacz = (wiersz) => {
        anuluj();
        if (wyslany) return;
        wyslany = true;
        pominKlik = true;
        dioxus.send(wiersz.dataset.id);
    };
    const nadol = (e) => {
        pominKlik = false;
        wyslany = false;
        wierszPalca = null;
        if (e.pointerType === 'mouse') return;
        const wiersz = e.target.closest('.wpis[data-id]');
        if (!wiersz) return;
        wierszPalca = wiersz;
        start = { x: e.clientX, y: e.clientY };
        licznik = setTimeout(() => zaznacz(wiersz), CZAS);
    };
    const ruch = (e) => {
        if (start && Math.hypot(e.clientX - start.x, e.clientY - start.y) > TOLERANCJA) {
            anuluj();
            wierszPalca = null;
        }
    };
    const klik = (e) => {
        if (pominKlik) {
            pominKlik = false;
            e.stopImmediatePropagation();
            e.preventDefault();
        }
    };
    const menu = (e) => {
        const wiersz = e.target.closest('.wpis[data-id]');
        if (!wiersz) return;
        e.preventDefault();
        if (wiersz === wierszPalca) zaznacz(wiersz);
    };
    if (window.__budzetPrzytrzymanieSprzatnij) window.__budzetPrzytrzymanieSprzatnij();
    const opcje = { capture: true };
    const nasluchy = [['pointerdown', nadol], ['pointermove', ruch], ['pointerup', anuluj],
        ['pointercancel', anuluj], ['click', klik], ['contextmenu', menu]];
    for (const [nazwa, f] of nasluchy) window.addEventListener(nazwa, f, opcje);
    window.__budzetPrzytrzymanieSprzatnij = () => {
        for (const [nazwa, f] of nasluchy) window.removeEventListener(nazwa, f, opcje);
    };
    await new Promise(() => {});
"#;

/// „1 zaznaczony”, „3 zaznaczone”, „5 zaznaczonych”.
pub fn tekst_zaznaczonych(liczba: usize) -> String {
    format!(
        "{liczba} {}",
        odmiana(liczba, "zaznaczony", "zaznaczone", "zaznaczonych")
    )
}

/// Ostatnia akcja z paskiem „… · Cofnij” na dole ekranu.
#[derive(Debug, Clone, PartialEq)]
pub enum DoCofniecia {
    Usuniete(Vec<ZapisanyWpis>),
    /// „Ten sam” z zaznaczenia (wynik jak w przeglądzie dubli).
    Polaczone(DecyzjaDubla),
    /// Usunięta kategoria (opis do przywrócenia).
    Kategoria(OpisKategorii),
    /// Zmiana kategorii, która objęła też inne wpisy z banku o tej samej nazwie.
    ZmianaKategorii(ZmienioneKategorie),
}

impl DoCofniecia {
    pub fn tekst(&self) -> String {
        match self {
            DoCofniecia::Usuniete(usuniete) => tekst_usuniecia(usuniete),
            DoCofniecia::Polaczone(DecyzjaDubla::TenSam { reczny, .. }) => {
                format!("Połączono „{}” z wpisem z banku", reczny.wpis.nazwa)
            }
            DoCofniecia::Polaczone(DecyzjaDubla::Rozne(_)) => "Oznaczono jako różne".to_string(),
            DoCofniecia::Kategoria(opis) => format!("Usunięto kategorię „{}”", opis.nazwa),
            DoCofniecia::ZmianaKategorii(zmienione) => tekst_zmiany_kategorii(zmienione.liczba()),
        }
    }
}

/// Pasek po usunięciu: jeden wpis z nazwy, kilka – liczbą.
pub fn tekst_usuniecia(usuniete: &[ZapisanyWpis]) -> String {
    match usuniete {
        [jeden] => format!("Usunięto „{}”", jeden.wpis.nazwa),
        _ => format!(
            "Usunięto {} {}",
            usuniete.len(),
            odmiana(usuniete.len(), "wpis", "wpisy", "wpisów")
        ),
    }
}

/// „Zmieniono 1 wpis”, „Zmieniono 3 wpisy”, „Zmieniono 5 wpisów”.
pub fn tekst_zmiany_kategorii(liczba: usize) -> String {
    format!(
        "Zmieniono {liczba} {}",
        odmiana(liczba, "wpis", "wpisy", "wpisów")
    )
}

/// „Kategoria dla 1 wpisu”, „Kategoria dla 3 wpisów”.
pub fn tytul_kategorii(liczba: usize) -> String {
    let wpisow = if liczba == 1 { "wpisu" } else { "wpisów" };
    format!("Kategoria dla {liczba} {wpisow}")
}

/// Górny pasek w trybie zaznaczania, w miejscu „‹ miesiąc ›”.
#[component]
pub fn PasekZaznaczenia(
    liczba: usize,
    on_usun: EventHandler<()>,
    on_kategoria: EventHandler<()>,
    /// „Ten sam” tylko dla pary: jeden wpis ręczny i jeden z banku.
    mozna_polaczyc: bool,
    on_ten_sam: EventHandler<()>,
    on_zakoncz: EventHandler<()>,
) -> Element {
    let slowo = odmiana(liczba, "zaznaczony", "zaznaczone", "zaznaczonych");
    rsx! {
        div { class: "zaznaczenie", role: "toolbar", "aria-label": "Zaznaczone wpisy",
            button {
                class: "zaznaczenie-zakoncz",
                "aria-label": "Zakończ zaznaczanie",
                onclick: move |_| on_zakoncz.call(()),
                "✕"
            }
            // Na telefonie sama liczba (pełny tekst się nie mieści obok trzech przycisków).
            span { class: "zaznaczenie-liczba", "aria-label": tekst_zaznaczonych(liczba),
                "{liczba}"
                span { class: "zaznaczenie-slowo", " {slowo}" }
            }
            button { class: "zaznaczenie-usun", onclick: move |_| on_usun.call(()), "Usuń" }
            button { class: "zaznaczenie-akcja", onclick: move |_| on_kategoria.call(()), "Kategoria" }
            button {
                class: "zaznaczenie-akcja",
                disabled: !mozna_polaczyc,
                title: "Połącz wpis ręczny z wpisem z banku",
                onclick: move |_| on_ten_sam.call(()),
                "Ten sam"
            }
        }
    }
}

/// Panel od dołu z wyborem kategorii dla zaznaczonych; wybór zapisuje od razu.
#[component]
pub fn PanelKategoriiZaznaczonych(
    /// Panel właśnie się chowa (animacja).
    zamyka: bool,
    liczba: usize,
    on_wybierz: EventHandler<String>,
    on_zamknij: EventHandler<()>,
) -> Element {
    rsx! {
        div {
            class: klasa("panel", zamyka),
            role: "dialog",
            "aria-label": tytul_kategorii(liczba),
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
            h4 { {tytul_kategorii(liczba)} }
            WyborKategorii { on_wybierz: move |kategoria| on_wybierz.call(kategoria) }
            div { class: "wskazowka", "Kategoria zapamięta się dla nazw tych wpisów, jak przy zmianie jednego." }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use budzet::data::Data;
    use budzet::szybki_wpis::Wpis;

    fn zapisany(nazwa: &str) -> ZapisanyWpis {
        ZapisanyWpis {
            id: nazwa.into(),
            wpis: Wpis {
                kwota_zl: -10,
                nazwa: nazwa.into(),
                kategoria: "Jedzenie".into(),
                data: Data::new(2026, 12, 5),
            },
            notatka: None,
            wyciag: None,
        }
    }

    #[test]
    fn pasek_po_polaczeniu_z_nazwa_recznego() {
        let polaczone = DoCofniecia::Polaczone(DecyzjaDubla::TenSam {
            reczny: Box::new(zapisany("biedra")),
            z_wyciagu: Box::new(zapisany("Biedronka")),
        });
        assert_eq!(polaczone.tekst(), "Połączono „biedra” z wpisem z banku");
        assert_eq!(
            DoCofniecia::Usuniete(vec![zapisany("kawa")]).tekst(),
            "Usunięto „kawa”"
        );
    }

    #[test]
    fn tytul_panelu_kategorii() {
        assert_eq!(tytul_kategorii(1), "Kategoria dla 1 wpisu");
        assert_eq!(tytul_kategorii(3), "Kategoria dla 3 wpisów");
    }

    #[test]
    fn liczba_zaznaczonych_z_odmiana() {
        assert_eq!(tekst_zaznaczonych(1), "1 zaznaczony");
        assert_eq!(tekst_zaznaczonych(3), "3 zaznaczone");
        assert_eq!(tekst_zaznaczonych(5), "5 zaznaczonych");
        assert_eq!(tekst_zaznaczonych(22), "22 zaznaczone");
    }

    #[test]
    fn pasek_usuniecia_jeden_z_nazwy_kilka_liczba() {
        assert_eq!(tekst_usuniecia(&[zapisany("biedra")]), "Usunięto „biedra”");
        assert_eq!(
            tekst_usuniecia(&[zapisany("a"), zapisany("b")]),
            "Usunięto 2 wpisy"
        );
        let piec: Vec<_> = ["a", "b", "c", "d", "e"].map(zapisany).into();
        assert_eq!(tekst_usuniecia(&piec), "Usunięto 5 wpisów");
    }

    #[test]
    fn pasek_zmiany_kategorii_z_liczba_wpisow() {
        assert_eq!(tekst_zmiany_kategorii(1), "Zmieniono 1 wpis");
        assert_eq!(tekst_zmiany_kategorii(3), "Zmieniono 3 wpisy");
        assert_eq!(tekst_zmiany_kategorii(12), "Zmieniono 12 wpisów");
    }
}
