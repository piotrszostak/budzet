//! Karta „Podsumowanie”: wpływy / wydatki / bilans i wykres wydatków narastająco na tle
//! zeszłego miesiąca i tempa limitów; osobno „W limitach zostało” na górze ekranu Limity.

use budzet::data::{Data, dni_w_miesiacu};
use budzet::limity::{Limity, policz_limity};
use budzet::podsumowanie::{podsumuj_miesiac, zapis_kwoty_wiersza};
use budzet::szybki_wpis::Wpis;
use budzet::wykres_narastajaco::{tempo_limitow, wydatki_narastajaco, zeszly_miesiac_narastajaco};
use dioxus::prelude::*;

const IKONA_WPLYWOW: &str = include_str!("ikony/arrow-down-left.svg");
const IKONA_WYDATKOW: &str = include_str!("ikony/arrow-up-right.svg");
const IKONA_ZOSTALO: &str = include_str!("ikony/wallet.svg");

/// Pole rysunku wykresu jak w makiecie; SVG rozciąga je na szerokość karty.
const SZEROKOSC: f64 = 300.0;
const WYSOKOSC: f64 = 90.0;

/// Góra ekranu Limity: ile zostało w limitach do końca miesiąca i ile to dziennie.
#[component]
pub fn ZostaloWLimitach(
    wpisy: ReadSignal<Vec<Wpis>>,
    miesiac: Data,
    dzisiaj: Data,
    limity: ReadSignal<Limity>,
) -> Element {
    let stan = policz_limity(
        &limity.read(),
        &wpisy.read(),
        miesiac.rok,
        miesiac.miesiac,
        dzisiaj,
    );
    if stan.kategorie.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "karta zostalo liczba",
            if stan.zostalo_zl < 0 {
                h3 { "Limity przekroczone o" }
                div { class: "zostalo-kwota przekroczone", "{kwota_ze_znakiem_minus(-stan.zostalo_zl)} zł" }
            } else {
                h3 { "W limitach zostało" }
                div { class: "zostalo-kwota", "{kwota_ze_znakiem_minus(stan.zostalo_zl)} zł" }
                if let Some(dziennie_zl) = stan.dziennie_zl {
                    div { class: "zostalo-dziennie", "ok. {kwota_ze_znakiem_minus(dziennie_zl)} zł dziennie" }
                }
            }
        }
    }
}

#[component]
pub fn KartaPodsumowania(
    wpisy: ReadSignal<Vec<Wpis>>,
    miesiac: Data,
    dzisiaj: Data,
    limity: ReadSignal<Limity>,
) -> Element {
    let lista = wpisy.read();
    let (rok, nr) = (miesiac.rok, miesiac.miesiac);
    let podsumowanie = podsumuj_miesiac(&lista, rok, nr);
    let stan = policz_limity(&limity.read(), &lista, rok, nr, dzisiaj);
    let suma_limitow: i64 = stan
        .kategorie
        .iter()
        .map(|kategoria| kategoria.limit_zl)
        .sum();

    let ten = wydatki_narastajaco(&lista, rok, nr, dzisiaj);
    let zeszly = zeszly_miesiac_narastajaco(&lista, rok, nr);
    let tempo = (suma_limitow > 0).then(|| tempo_limitow(suma_limitow, rok, nr));
    let dni = dni_w_miesiacu(rok, nr);
    let gora = gora_osi(
        [Some(&ten), zeszly.as_ref(), tempo.as_ref()]
            .into_iter()
            .flatten()
            .filter_map(|seria| seria.last().copied()),
    );
    let linia = |seria: &[i64]| zapis_punktow(&punkty_linii(seria, dni, gora));
    let kropka = punkty_linii(&ten, dni, gora).last().copied();
    let jest_wykres = !ten.is_empty() || zeszly.is_some() || tempo.is_some();
    let nazwa = miesiac.nazwa_miesiaca();
    let nazwa_zeszlego = miesiac.przesun_miesiac(-1).nazwa_miesiaca().to_lowercase();

    rsx! {
        div { class: "karta podsum",
            h3 { "{nazwa}" }
            div { class: "bilans liczba",
                Suma {
                    etykieta: "Wpływy",
                    ikona: IKONA_WPLYWOW,
                    kwota: zapis_kwoty_wiersza(podsumowanie.wplywy_zl),
                    klasa: "podsum-wplyw",
                }
                Suma {
                    etykieta: "Wydatki",
                    ikona: IKONA_WYDATKOW,
                    kwota: zapis_kwoty_wiersza(podsumowanie.wydatki_zl),
                    klasa: "",
                }
                Suma {
                    etykieta: "Bilans",
                    ikona: IKONA_ZOSTALO,
                    kwota: kwota_ze_znakiem_minus(podsumowanie.bilans_zl),
                    klasa: "",
                }
            }
            if jest_wykres {
                svg {
                    class: "podsum-wykres",
                    "viewBox": "0 -4 {SZEROKOSC} {WYSOKOSC + 8.0}",
                    "preserveAspectRatio": "none",
                    "aria-hidden": "true",
                    if let Some(tempo) = &tempo {
                        polyline { class: "podsum-tempo", points: linia(tempo) }
                    }
                    if let Some(zeszly) = &zeszly {
                        polyline { class: "podsum-zeszly", points: linia(zeszly) }
                    }
                    polyline { class: "podsum-ten", points: linia(&ten) }
                    if let Some((x, y)) = kropka {
                        circle {
                            class: "podsum-kropka",
                            cx: "{x:.1}",
                            cy: "{y:.1}",
                            r: "3.5",
                        }
                    }
                }
                div { class: "podsum-legenda",
                    span {
                        i { class: "podsum-l-ten" }
                        "{nazwa.to_lowercase()}"
                    }
                    if zeszly.is_some() {
                        span {
                            i { class: "podsum-l-zeszly" }
                            "{nazwa_zeszlego}"
                        }
                    }
                    if tempo.is_some() {
                        span {
                            i { class: "podsum-l-tempo" }
                            "tempo limitów"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Suma(
    etykieta: &'static str,
    ikona: &'static str,
    kwota: String,
    klasa: &'static str,
) -> Element {
    rsx! {
        div {
            span { class: "podsum-et",
                span { class: "podsum-ik", "aria-hidden": "true", dangerous_inner_html: ikona }
                "{etykieta}"
            }
            strong { class: klasa,
                "{kwota}"
                span { class: "podsum-zl", "\u{a0}zł" }
            }
        }
    }
}

/// „2 878”, „−120”: bez plusa i „zł”, z minusem (U+2212), gdy ujemne.
fn kwota_ze_znakiem_minus(kwota_zl: i64) -> String {
    let bez_znaku = zapis_kwoty_wiersza(-kwota_zl.abs());
    if kwota_zl < 0 {
        format!("−{bez_znaku}")
    } else {
        bez_znaku
    }
}

/// Góra osi: największa końcowa wartość serii z 5% zapasu (jak w makiecie), co najmniej 1 zł.
fn gora_osi(koncowe_wartosci: impl Iterator<Item = i64>) -> f64 {
    koncowe_wartosci.max().unwrap_or(0).max(1) as f64 * 1.05
}

/// Punkty linii w polu 300×90: dzień 1 przy lewej krawędzi, ostatni dzień miesiąca przy prawej,
/// 0 zł na dole, `gora` na górze. Element `i` serii to dzień `i + 1`; dni ponad długość
/// miesiąca (zeszły miesiąc był dłuższy) są pomijane, jak w makiecie.
fn punkty_linii(seria: &[i64], dni_miesiaca: u32, gora: f64) -> Vec<(f64, f64)> {
    let ostatni = f64::from(dni_miesiaca.max(2) - 1);
    seria
        .iter()
        .take(dni_miesiaca as usize)
        .enumerate()
        .map(|(i, &wartosc)| {
            let x = i as f64 / ostatni * SZEROKOSC;
            let y = WYSOKOSC - wartosc as f64 / gora * WYSOKOSC;
            (x, y)
        })
        .collect()
}

fn zapis_punktow(punkty: &[(f64, f64)]) -> String {
    punkty
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn punkty_od_lewej_do_prawej_i_od_dolu_do_gory() {
        assert_eq!(
            punkty_linii(&[0, 50, 100], 3, 100.0),
            vec![(0.0, 90.0), (150.0, 45.0), (300.0, 0.0)]
        );
    }

    #[test]
    fn dluzszy_zeszly_miesiac_ucina_sie_na_prawej_krawedzi() {
        let punkty = punkty_linii(&[0; 31], 30, 1.0);
        assert_eq!(punkty.len(), 30);
        assert_eq!(punkty[29].0, 300.0);
    }

    #[test]
    fn biezacy_miesiac_konczy_sie_na_dzisiaj() {
        let punkty = punkty_linii(&[0; 4], 30, 1.0);
        assert!((punkty[3].0 - 3.0 / 29.0 * 300.0).abs() < 1e-9);
    }

    #[test]
    fn gora_osi_z_zapasem_i_nigdy_zero() {
        assert_eq!(gora_osi([100, 3000, 40].into_iter()), 3150.0);
        assert_eq!(gora_osi([0, 0].into_iter()), 1.05);
        assert_eq!(gora_osi(std::iter::empty()), 1.05);
    }

    #[test]
    fn zapis_punktow_z_jednym_miejscem_po_przecinku() {
        assert_eq!(
            zapis_punktow(&[(0.0, 90.0), (10.345, 4.0)]),
            "0.0,90.0 10.3,4.0"
        );
    }

    #[test]
    fn zostalo_bez_plusa_z_minusem() {
        assert_eq!(kwota_ze_znakiem_minus(2878), "2\u{a0}878");
        assert_eq!(kwota_ze_znakiem_minus(-120), "−120");
        assert_eq!(kwota_ze_znakiem_minus(0), "0");
    }
}
