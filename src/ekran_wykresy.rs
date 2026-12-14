//! Karty wykresów: kategorie (pierścień albo paski), kalendarz, największe wydatki.

use budzet::data::Data;
use budzet::podsumowanie::{zapis_kwoty, zapis_kwoty_wiersza};
use budzet::szybki_wpis::Wpis;
use budzet::wykresy::{
    KalendarzMiesiaca, WydatkiWedlugKategorii, kalendarz_miesiaca, najwieksze_wydatki,
    srednia_dzienna, wydatki_dnia, wydatki_wedlug_kategorii,
};
use dioxus::prelude::*;

use crate::chowanie::klasa;
use crate::pastylka::{Pastylka, wyglad};

const IKONA_KALENDARZA: &str = include_str!("ikony/calendar-blank.svg");
const DNI_TYGODNIA: [&str; 7] = ["pn", "wt", "śr", "cz", "pt", "sb", "nd"];
const ILE_NAJWIEKSZYCH: usize = 5;
const PROMIEN_PIERSCIENIA: f64 = 52.0;
/// Odstęp między łukami kategorii na obwodzie pierścienia (w jednostkach `viewBox`).
const PRZERWA_PIERSCIENIA: f64 = 2.0;

/// Rodzaj wykresu kategorii w karcie z przełącznikiem.
#[derive(Clone, Copy, PartialEq)]
enum Wykres {
    Pierscien,
    Paski,
    Slupki,
}

/// Przyciski przełącznika w kolejności; nowy wykres = nowa pozycja tu i w `wykres_kategorii`.
const PRZELACZNIK: [(Wykres, &str); 3] = [
    (Wykres::Pierscien, "Pierścień"),
    (Wykres::Paski, "Paski"),
    (Wykres::Slupki, "Słupki"),
];

/// Karty: wykres kategorii z przełącznikiem, kalendarz, największe wydatki (telefon i komputer tak samo).
/// `on_dzien` – dotknięty dzień kalendarza z wydatkami (panel dnia otwiera ekran główny).
#[component]
pub fn KartaWykresow(
    wpisy: ReadSignal<Vec<Wpis>>,
    miesiac: Data,
    dzisiaj: Data,
    on_dzien: EventHandler<Data>,
    /// Dotknięty wydatek z „Największych wydatków”: jego miejsce w `wpisy`.
    on_wpis: EventHandler<usize>,
) -> Element {
    let wybrany = use_signal(|| Wykres::Pierscien);
    let wpisy = wpisy.read();
    let kategorie = wydatki_wedlug_kategorii(&wpisy, miesiac.rok, miesiac.miesiac);
    if kategorie.suma_zl == 0 {
        return rsx! {
            div { class: "karta wykr-pusto",
                h3 { "Podsumowanie" }
                span { class: "wykr-pusto-ik", "aria-hidden": "true", dangerous_inner_html: IKONA_KALENDARZA }
                p { "Brak wydatków w tym miesiącu." }
                p { class: "wskazowka", "Wykresy pojawią się po pierwszym wydatku." }
            }
        };
    }
    let kalendarz = kalendarz_miesiaca(&wpisy, miesiac.rok, miesiac.miesiac);
    let srednia = srednia_dzienna(&wpisy, miesiac.rok, miesiac.miesiac, dzisiaj);
    let najwieksze = najwieksze_wydatki(&wpisy, miesiac.rok, miesiac.miesiac, ILE_NAJWIEKSZYCH);

    rsx! {
        div { class: "karta",
            h3 { "Wydatki według kategorii" }
            {przelacznik(wybrany)}
            {wykres_kategorii(wybrany(), &kategorie)}
        }
        div { class: "karta",
            h3 { class: "wykr-naglowek-sredniej",
                span { "Wydatki dzień po dniu" }
                if let Some(srednia_zl) = srednia {
                    span { class: "wykr-srednia", "średnio {zapis_kwoty_wiersza(-srednia_zl)} zł/dzień" }
                }
            }
            {kalendarz_dni(&kalendarz, miesiac, dzisiaj, on_dzien)}
        }
        div { class: "karta wykr-top",
            h3 { "Największe wydatki" }
            for (numer, wpis) in najwieksze.iter().enumerate() {
                {najwiekszy(numer, wpis, kategorie.suma_zl, miejsce(&wpisy, wpis), on_wpis)}
            }
        }
    }
}

fn przelacznik(mut wybrany: Signal<Wykres>) -> Element {
    rsx! {
        div { class: "wykr-segment", role: "group", "aria-label": "Rodzaj wykresu",
            for (rodzaj, nazwa) in PRZELACZNIK {
                button {
                    key: "{nazwa}",
                    class: if rodzaj == wybrany() { "wl" },
                    "aria-pressed": rodzaj == wybrany(),
                    onclick: move |_| wybrany.set(rodzaj),
                    "{nazwa}"
                }
            }
        }
    }
}

fn wykres_kategorii(wykres: Wykres, kategorie: &WydatkiWedlugKategorii) -> Element {
    match wykres {
        Wykres::Pierscien => pierscien(kategorie),
        Wykres::Paski => paski(kategorie),
        Wykres::Slupki => slupki(kategorie),
    }
}

fn pierscien(kategorie: &WydatkiWedlugKategorii) -> Element {
    let obwod = 2.0 * std::f64::consts::PI * PROMIEN_PIERSCIENIA;
    let kwoty: Vec<i64> = kategorie.kategorie.iter().map(|k| k.wydane_zl).collect();
    let luki = luki_pierscienia(&kwoty, obwod, PRZERWA_PIERSCIENIA);
    let suma = zapis_kwoty_wiersza(-kategorie.suma_zl);
    rsx! {
        div { class: "wykr-pierscien",
            svg {
                view_box: "0 0 140 140",
                width: "150",
                height: "150",
                role: "img",
                "aria-label": "Wydane {suma} zł",
                g { transform: "rotate(-90 70 70)",
                    for (kategoria, luk) in kategorie.kategorie.iter().zip(luki) {
                        circle {
                            key: "{kategoria.kategoria}",
                            r: "{PROMIEN_PIERSCIENIA}",
                            cx: "70",
                            cy: "70",
                            style: "{zmienne_koloru(&kategoria.kategoria)} stroke-dasharray: {luk.dlugosc:.2} {obwod:.2}; stroke-dashoffset: {-luk.poczatek:.2};",
                        }
                    }
                }
                text { x: "70", y: "68", class: "wykr-suma", "{suma}" }
                text { x: "70", y: "86", class: "wykr-pod", "zł wydane" }
            }
        }
        for kategoria in kategorie.kategorie.iter() {
            div { key: "{kategoria.kategoria}", class: "wykr-kat",
                {kolko(&kategoria.kategoria)}
                span { class: "wykr-nazwa", {nazwa(&kategoria.kategoria)} }
                span { class: "wykr-proc liczba", "{kategoria.procent}%" }
                span { class: "wykr-kw liczba", {zapis_kwoty_wiersza(-kategoria.wydane_zl)} }
            }
        }
    }
}

fn paski(kategorie: &WydatkiWedlugKategorii) -> Element {
    let najwiecej = kategorie.kategorie.first().map_or(1, |k| k.wydane_zl);
    rsx! {
        for kategoria in kategorie.kategorie.iter() {
            div { key: "{kategoria.kategoria}", class: "wykr-pasek",
                {kolko(&kategoria.kategoria)}
                div {
                    div { class: "wykr-pasek-gora",
                        span { class: "wykr-nazwa", {nazwa(&kategoria.kategoria)} }
                        span { class: "wykr-kw liczba", {zapis_kwoty_wiersza(-kategoria.wydane_zl)} }
                    }
                    div { class: "wykr-tor", style: zmienne_koloru(&kategoria.kategoria),
                        i { style: "width: {dlugosc(kategoria.wydane_zl, najwiecej)}" }
                    }
                }
            }
        }
    }
}

/// Pionowe słupki obok siebie: kwota nad słupkiem, ikona kategorii pod nim (najwyższy = największa kategoria).
fn slupki(kategorie: &WydatkiWedlugKategorii) -> Element {
    let najwiecej = kategorie.kategorie.first().map_or(1, |k| k.wydane_zl);
    rsx! {
        div { class: "wykr-slupki",
            for kategoria in kategorie.kategorie.iter() {
                div {
                    key: "{kategoria.kategoria}",
                    class: "wykr-slupek",
                    title: nazwa(&kategoria.kategoria),
                    span { class: "wykr-kw liczba", {zapis_kwoty_wiersza(-kategoria.wydane_zl)} }
                    div { class: "wykr-slupek-tor", style: zmienne_koloru(&kategoria.kategoria),
                        i { style: "height: {dlugosc(kategoria.wydane_zl, najwiecej)}" }
                    }
                    {kolko(&kategoria.kategoria)}
                    span { class: "wykr-slupek-nazwa", {nazwa(&kategoria.kategoria)} }
                }
            }
        }
    }
}

fn kalendarz_dni(
    kalendarz: &KalendarzMiesiaca,
    miesiac: Data,
    dzisiaj: Data,
    on_dzien: EventHandler<Data>,
) -> Element {
    let najwiecej = kalendarz.wydane_dnia_zl.iter().copied().max().unwrap_or(0);
    rsx! {
        div { class: "wykr-kal",
            for nazwa in DNI_TYGODNIA {
                div { key: "{nazwa}", class: "wykr-dn", "{nazwa}" }
            }
            for numer in 0..kalendarz.dzien_tygodnia_pierwszego {
                div { key: "puste-{numer}" }
            }
            for (pozycja, &wydane) in kalendarz.wydane_dnia_zl.iter().enumerate() {
                {dzien_kalendarza(Data::new(miesiac.rok, miesiac.miesiac, pozycja as u32 + 1), wydane, najwiecej, dzisiaj, on_dzien)}
            }
        }
    }
}

/// Dzień z wydatkami (do dziś) to przycisk otwierający panel dnia; pozostałe nie reagują.
fn dzien_kalendarza(
    data: Data,
    wydane_zl: i64,
    najwiecej_zl: i64,
    dzisiaj: Data,
    on_dzien: EventHandler<Data>,
) -> Element {
    let klasa = if data == dzisiaj {
        "wykr-dzien wykr-dzis"
    } else if data > dzisiaj {
        "wykr-dzien wykr-przysz"
    } else {
        "wykr-dzien"
    };
    let styl = format!("--a: {:.3}", natezenie_dnia(wydane_zl, najwiecej_zl));
    if wydane_zl > 0 && data <= dzisiaj {
        let kwota = zapis_kwoty_wiersza(-wydane_zl);
        rsx! {
            button {
                key: "{data.dzien}",
                class: klasa,
                style: styl,
                "aria-label": "{data.dzien}.{data.miesiac:02}, wydane {kwota} zł",
                onclick: move |_| on_dzien.call(data),
                span { "{data.dzien}" }
                em { class: "liczba", "{kwota}" }
            }
        }
    } else {
        rsx! {
            div {
                key: "{data.dzien}",
                class: klasa,
                style: styl,
                span { "{data.dzien}" }
                if wydane_zl > 0 {
                    em { class: "liczba", {zapis_kwoty_wiersza(-wydane_zl)} }
                }
            }
        }
    }
}

/// Panel od dołu z wydatkami dnia dotkniętego w kalendarzu: data i suma, pod nimi wiersze
/// jak na liście wpisów. Wiersze na razie nic nie robią. Escape zamyka (fokus na panelu).
#[component]
pub fn PanelDnia(
    /// Panel właśnie się chowa (animacja).
    zamyka: bool,
    data: Data,
    dzisiaj: Data,
    wpisy: ReadSignal<Vec<Wpis>>,
    on_zamknij: EventHandler<()>,
    /// Dotknięty wydatek: jego miejsce w `wpisy`.
    on_wpis: EventHandler<usize>,
) -> Element {
    let wpisy = wpisy.read();
    let wydatki = wydatki_dnia(&wpisy, data);
    let suma_zl: i64 = wydatki.iter().map(|wpis| wpis.kwota_zl).sum();
    rsx! {
        div {
            class: klasa("panel panel-dnia", zamyka),
            role: "dialog",
            "aria-label": "Wydatki dnia",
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
            h4 { class: "panel-dnia-gora",
                span { {data.etykieta(dzisiaj)} }
                span { class: "liczba", {zapis_kwoty(suma_zl)} }
            }
            div { class: "panel-dnia-wpisy",
                for (numer, wpis) in wydatki.iter().enumerate() {
                    div { key: "{numer}", class: "wpis", onclick: {
                            let miejsce = miejsce(&wpisy, wpis);
                            move |_| on_wpis.call(miejsce)
                        },
                        div { class: "opis",
                            div { class: "nazwa", "{wpis.nazwa}" }
                            Pastylka { kategoria: wpis.kategoria.clone() }
                        }
                        div { class: "kwota", {zapis_kwoty_wiersza(wpis.kwota_zl)} }
                    }
                }
            }
        }
    }
}

/// Miejsce wpisu w `wpisy` (wpis to odwołanie do jednego z nich, nie kopia).
fn miejsce(wpisy: &[Wpis], wpis: &Wpis) -> usize {
    wpisy
        .iter()
        .position(|inny| std::ptr::eq(inny, wpis))
        .expect("wpis pochodzi z tej listy")
}

fn najwiekszy(
    numer: usize,
    wpis: &Wpis,
    suma_zl: i64,
    miejsce: usize,
    on_wpis: EventHandler<usize>,
) -> Element {
    let wydane_zl = -wpis.kwota_zl;
    rsx! {
        div { key: "{numer}", class: "wykr-top-poz", onclick: move |_| on_wpis.call(miejsce),
            div { class: "wpis",
                div { class: "opis",
                    div { class: "nazwa", "{wpis.nazwa}" }
                    Pastylka { kategoria: wpis.kategoria.clone() }
                }
                div { class: "kwota", {zapis_kwoty_wiersza(wpis.kwota_zl)} }
            }
            div { class: "wykr-top-pasek",
                div { class: "wykr-tor",
                    i { style: "width: {dlugosc(wydane_zl, suma_zl)}" }
                }
                span { class: "liczba", "{procent_kwoty(wydane_zl, suma_zl)}%" }
            }
        }
    }
}

/// Kółko w kolorze kategorii z jej ikoną (przy pierścieniu, paskach i słupkach).
fn kolko(kategoria: &str) -> Element {
    let ikona = wyglad(kategoria).ikona;
    rsx! {
        span {
            class: "wykr-kolko",
            style: zmienne_koloru(kategoria),
            "aria-hidden": "true",
            dangerous_inner_html: ikona,
        }
    }
}

fn zmienne_koloru(kategoria: &str) -> String {
    crate::pastylka::zmienne_koloru(&wyglad(kategoria).kolor)
}

fn nazwa(kategoria: &str) -> String {
    wyglad(kategoria).nazwa
}

/// Długość paska albo wysokość słupka w procentach największej kwoty.
fn dlugosc(kwota_zl: i64, calosc_zl: i64) -> String {
    format!("{:.1}%", kwota_zl as f64 * 100.0 / calosc_zl.max(1) as f64)
}

/// Łuk pierścienia na obwodzie koła: `dlugosc` to `stroke-dasharray`, `poczatek` – minus `stroke-dashoffset`.
#[derive(Debug, PartialEq)]
struct Luk {
    dlugosc: f64,
    poczatek: f64,
}

/// Łuki kolejnych kwot, każdy skrócony o `przerwa`, żeby kategorie były od siebie oddzielone.
/// Jedna kategoria to pełne koło bez przerwy.
fn luki_pierscienia(kwoty: &[i64], obwod: f64, przerwa: f64) -> Vec<Luk> {
    let suma: i64 = kwoty.iter().sum();
    let przerwa = if kwoty.len() > 1 { przerwa } else { 0.0 };
    let mut poczatek = 0.0;
    kwoty
        .iter()
        .map(|&kwota| {
            let pelna = kwota as f64 * obwod / suma as f64;
            let luk = Luk {
                dlugosc: (pelna - przerwa).max(0.0),
                poczatek,
            };
            poczatek += pelna;
            luk
        })
        .collect()
}

/// Natężenie koloru dnia w kalendarzu (0 – brak wydatków, 0,72 – dzień z największą kwotą).
/// Pierwiastek wyrównuje różnice, żeby jeden duży wydatek nie wygaszał reszty dni.
fn natezenie_dnia(wydane_zl: i64, najwiecej_zl: i64) -> f64 {
    if wydane_zl <= 0 || najwiecej_zl <= 0 {
        return 0.0;
    }
    0.12 + 0.6 * (wydane_zl as f64 / najwiecej_zl as f64).sqrt()
}

/// Procent sumy zaokrąglony do całych (połówka w górę).
fn procent_kwoty(kwota_zl: i64, suma_zl: i64) -> u32 {
    ((kwota_zl * 200 + suma_zl) / (2 * suma_zl)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luk(dlugosc: f64, poczatek: f64) -> Luk {
        Luk { dlugosc, poczatek }
    }

    #[test]
    fn luki_po_kolei_z_przerwa_miedzy_kategoriami() {
        assert_eq!(
            luki_pierscienia(&[300, 150, 50], 100.0, 2.0),
            vec![luk(58.0, 0.0), luk(28.0, 60.0), luk(8.0, 90.0)]
        );
    }

    #[test]
    fn luk_krotszy_niz_przerwa_ma_zerowa_dlugosc() {
        assert_eq!(
            luki_pierscienia(&[98, 1, 1], 100.0, 2.0),
            vec![luk(96.0, 0.0), luk(0.0, 98.0), luk(0.0, 99.0)]
        );
    }

    #[test]
    fn jedna_kategoria_to_pelne_kolo_bez_przerwy() {
        assert_eq!(luki_pierscienia(&[500], 100.0, 2.0), vec![luk(100.0, 0.0)]);
    }

    #[test]
    fn dzien_bez_wydatkow_bez_koloru_najwiekszy_najciemniejszy() {
        assert_eq!(natezenie_dnia(0, 400), 0.0);
        assert!((natezenie_dnia(400, 400) - 0.72).abs() < 1e-9);
        assert!((natezenie_dnia(100, 400) - 0.42).abs() < 1e-9);
    }

    #[test]
    fn procent_kwoty_zaokraglony_do_calych() {
        assert_eq!(procent_kwoty(1100, 3640), 30);
        assert_eq!(procent_kwoty(1, 200), 1);
        assert_eq!(procent_kwoty(1, 201), 0);
        assert_eq!(procent_kwoty(3640, 3640), 100);
    }
}
