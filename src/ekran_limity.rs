//! Karta limitów (krok 6): paski z kreską tempa, „zostało”, edycja kwot.

use budzet::data::Data;
use budzet::kategorie::BEZ_KATEGORII;
use std::collections::HashMap;

use budzet::limity::{Limity, StanKategorii, StanLimitu, policz_limity, propozycje_limitow};
use budzet::podsumowanie::zapis_kwoty_wiersza;
use budzet::szybki_wpis::Wpis;
use dioxus::prelude::*;

use crate::chowanie::{klasa, schowaj};
use crate::pastylka::{Pastylka, Wyglad, ZestawKategorii, wyglad, zmienne_koloru};

const IKONA_UWAGI: &str = include_str!("ikony/warning-circle.svg");
/// Kategoria wpływów nie dostaje limitu wydatków.
const WYPLATA: &str = "Wypłata";

#[component]
pub fn KartaLimitow(
    wpisy: ReadSignal<Vec<Wpis>>,
    miesiac: Data,
    dzisiaj: Data,
    limity: ReadSignal<Limity>,
    /// Nowe kwoty dla oglądanego miesiąca (0 = bez limitu).
    on_zapisz: EventHandler<Vec<(String, i64)>>,
) -> Element {
    let mut edycja_otwarta = use_signal(|| false);
    // Okno limitów właśnie się chowa (animacja).
    let zamyka = use_signal(|| false);
    let mut stan = policz_limity(
        &limity.read(),
        &wpisy.read(),
        miesiac.rok,
        miesiac.miesiac,
        dzisiaj,
    );
    kolejnosc_wykorzystania(&mut stan.kategorie);
    rsx! {
        div {
            class: "karta limit-karta",
            onclick: move |_| edycja_otwarta.set(true),
            h3 {
                "Limity"
                button { class: "limit-edytuj", "Edytuj" }
            }
            if stan.kategorie.is_empty() {
                p { class: "limit-pusto", "Bez limitów. Dotknij, żeby ustawić." }
            }
            // Wszystkie limity także na telefonie: ekran Limity ma miejsce na każdą kategorię wydatków.
            for kategoria in stan.kategorie {
                WierszLimitu { key: "{kategoria.kategoria}", stan: kategoria }
            }
        }
        // Poza kartą, żeby dotknięcia w panelu nie otwierały go od nowa.
        if edycja_otwarta() {
            PanelLimitow {
                zamyka: zamyka(),
                limity,
                miesiac,
                propozycje: propozycje_limitow(&wpisy.read(), miesiac.rok, miesiac.miesiac),
                on_zapisz: move |kwoty| {
                    on_zapisz.call(kwoty);
                    schowaj(zamyka, move || edycja_otwarta.set(false));
                },
                on_zamknij: move |_| schowaj(zamyka, move || edycja_otwarta.set(false)),
            }
        }
    }
}

#[component]
fn WierszLimitu(stan: StanKategorii) -> Element {
    let Wyglad {
        nazwa,
        kolor,
        ikona,
    } = wyglad(&stan.kategoria);
    let klasa_stanu = match stan.stan {
        StanLimitu::WNormie => "",
        StanLimitu::SzybciejNizTempo => " limit-ostrz",
        StanLimitu::Przekroczony => " limit-przekr",
    };
    let zostalo = if stan.stan == StanLimitu::Przekroczony {
        format!("{} ponad", liczba(-stan.zostalo_zl))
    } else {
        format!("zostało {}", liczba(stan.zostalo_zl))
    };
    let wydane_z_limitu = format!("{} z {}", liczba(stan.wydane_zl), liczba(stan.limit_zl));
    let odcinki = pasek(&stan);
    let szerokosc_wydanych = format!("width: {:.2}%", odcinki.wydane);
    let polozenie_kreski = format!("left: {:.2}%", odcinki.kreska);
    rsx! {
        div { class: "limit-wiersz{klasa_stanu}",
            span {
                class: "limit-kolko",
                style: zmienne_koloru(&kolor),
                "aria-hidden": "true",
                dangerous_inner_html: ikona,
            }
            div { class: "limit-srodek",
                div { class: "limit-gora",
                    span { "{nazwa}" }
                    span { class: "limit-zostalo liczba",
                        if stan.stan != StanLimitu::WNormie {
                            span {
                                class: "limit-uwaga",
                                "aria-hidden": "true",
                                dangerous_inner_html: IKONA_UWAGI,
                            }
                        }
                        "{zostalo}"
                    }
                }
                div { class: "limit-tor", "aria-hidden": "true",
                    span { class: "limit-wydane", style: szerokosc_wydanych }
                    if let Some(ponad_od) = odcinki.ponad_od {
                        span { class: "limit-ponad", style: format!("left: {ponad_od:.2}%") }
                    }
                    span { class: "limit-kreska", style: polozenie_kreski }
                }
                div { class: "limit-ile liczba", "{wydane_z_limitu}" }
            }
        }
    }
}

/// Edycja kwot: zmiany trafiają do wspólnych limitów dopiero po „Zapisz” (jak w makiecie).
#[component]
fn PanelLimitow(
    /// Okno właśnie się chowa (animacja).
    zamyka: bool,
    limity: ReadSignal<Limity>,
    miesiac: Data,
    /// Kategoria → proponowana kwota (średnia z ostatnich miesięcy); dotknięcie wpisuje ją do pola.
    propozycje: HashMap<String, i64>,
    on_zapisz: EventHandler<Vec<(String, i64)>>,
    on_zamknij: EventHandler<()>,
) -> Element {
    let zestaw = use_context::<ZestawKategorii>();
    let mut pola = use_signal(|| {
        zestaw
            .peek()
            .lista()
            .into_iter()
            .map(|opis| opis.id)
            .filter(|kategoria| kategoria != WYPLATA && kategoria != BEZ_KATEGORII)
            .map(|kategoria| {
                let kwota = limity.peek().kwota(&kategoria);
                (
                    kategoria,
                    kwota.map(|kwota| kwota.to_string()).unwrap_or_default(),
                )
            })
            .collect::<Vec<_>>()
    });
    let mut bledne = use_signal(Vec::<String>::new);
    // Pole dostało fokus, a dotknięcie jeszcze się nie skończyło: kliknięcie zaznacza kwotę ponownie,
    // bo puszczenie palca stawia kursor tam, gdzie dotknął. Następne dotknięcie już tylko ustawia kursor.
    let mut swiezy_fokus = use_signal(|| false);
    let mut zapisz = move || {
        let odczytane: Vec<(String, Option<i64>)> = pola
            .read()
            .iter()
            .map(|(kategoria, tekst)| (kategoria.clone(), odczytaj_kwote(tekst)))
            .collect();
        let zle: Vec<String> = odczytane
            .iter()
            .filter(|(_, kwota)| kwota.is_none())
            .map(|(kategoria, _)| kategoria.clone())
            .collect();
        if !zle.is_empty() {
            bledne.set(zle);
            return;
        }
        on_zapisz.call(
            odczytane
                .into_iter()
                .map(|(kategoria, kwota)| (kategoria, kwota.unwrap_or(0)))
                .collect(),
        );
    };
    rsx! {
        div { class: klasa("zaslona limit-zaslona", zamyka), onclick: move |_| on_zamknij.call(()) }
        div {
            class: klasa("panel limit-panel", zamyka),
            role: "dialog",
            "aria-label": "Edycja limitów",
            onkeydown: move |zdarzenie| {
                if zdarzenie.key() == Key::Escape {
                    on_zamknij.call(());
                }
            },
            div { class: "uchwyt" }
            h4 { "Limity na {miesiac.nazwa_miesiaca().to_lowercase()} {miesiac.rok}" }
            for (pozycja , (kategoria , tekst) , nazwa) in pola
                .read()
                .iter()
                .cloned()
                .enumerate()
                .map(|(pozycja, (kategoria, tekst))| {
                    let nazwa = wyglad(&kategoria).nazwa;
                    (pozycja, (kategoria, tekst), nazwa)
                })
            {
                label { key: "{kategoria}", class: "limit-edyt",
                    Pastylka { kategoria: kategoria.clone() }
                    match propozycje.get(&kategoria).copied() {
                        Some(kwota) => {
                            let kategoria = kategoria.clone();
                            rsx! {
                            button {
                                class: "limit-propozycja liczba",
                                "aria-label": "Wpisz propozycję {kwota} zł: {nazwa}",
                                onclick: move |zdarzenie| {
                                    zdarzenie.prevent_default();
                                    pola.write()[pozycja].1 = kwota.to_string();
                                    bledne.write().retain(|zla| *zla != kategoria);
                                },
                                "propozycja {zapis_kwoty_wiersza(-kwota)}"
                            }
                            }
                        }
                        None => rsx! { span {} },
                    }
                    input {
                        class: if bledne.read().contains(&kategoria) { "limit-pole liczba limit-zle" } else { "limit-pole liczba" },
                        inputmode: "numeric",
                        autocomplete: "off",
                        placeholder: "bez limitu",
                        "aria-label": "Limit: {nazwa}",
                        value: "{tekst}",
                        onfocus: move |_| {
                            swiezy_fokus.set(true);
                            zaznacz_cale_pole();
                        },
                        onclick: move |_| {
                            if swiezy_fokus() {
                                swiezy_fokus.set(false);
                                zaznacz_cale_pole();
                            }
                        },
                        oninput: move |zdarzenie| {
                            swiezy_fokus.set(false);
                            pola.write()[pozycja].1 = zdarzenie.value();
                        },
                        onkeydown: move |zdarzenie| {
                            if zdarzenie.key() == Key::Enter {
                                zapisz();
                            }
                        },
                    }
                }
            }
            if !bledne.read().is_empty() {
                div { class: "limit-blad", "Wpisz pełne złote, np. 500, albo zostaw puste." }
            }
            div { class: "wskazowka", "Puste pole = bez limitu." }
            div { class: "limit-przyciski",
                button { onclick: move |_| on_zamknij.call(()), "Anuluj" }
                button { class: "limit-glowny", onclick: move |_| zapisz(), "Zapisz" }
            }
        }
    }
}

/// Zaznacza całą kwotę w polu z fokusem, żeby wpisana zastąpiła starą zamiast dopisać się do niej
/// (kwota dosunięta do prawej: dotknięcie pustego miejsca z lewej stawiało kursor przed nią).
fn zaznacz_cale_pole() {
    spawn(async {
        let _ = document::eval("document.activeElement?.select?.(); return true;")
            .join::<bool>()
            .await;
    });
}

/// Kwota bez znaku i „zł”, z odstępami tysięcy jak w wierszu wpisu („1 000”).
fn liczba(kwota_zl: i64) -> String {
    // Wiersz wpisu pisze wydatek (kwotę ujemną) bez znaku.
    zapis_kwoty_wiersza(-kwota_zl.abs())
}

/// Odcinki paska w procentach jego szerokości.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pasek {
    /// Szary albo żółty odcinek od lewej: wydane, najwyżej do limitu.
    wydane: f64,
    /// Czerwony odcinek ponad limit: od tego miejsca do prawego końca.
    ponad_od: Option<f64>,
    /// Kreska „gdzie powinieneś być dziś”.
    kreska: f64,
}

/// Pasek mieści większą z kwot: limit albo wydane, więc po przekroczeniu limit przesuwa się w lewo.
fn pasek(stan: &StanKategorii) -> Pasek {
    let skala = stan.limit_zl.max(stan.wydane_zl).max(1) as f64;
    let procent = |kwota_zl: i64| kwota_zl as f64 * 100.0 / skala;
    Pasek {
        wydane: procent(stan.wydane_zl.min(stan.limit_zl)),
        ponad_od: (stan.wydane_zl > stan.limit_zl).then(|| procent(stan.limit_zl)),
        kreska: procent(stan.tempo_dzis_zl),
    }
}

/// Najbardziej wykorzystane limity na górze (wydane ÷ limit malejąco); przy remisie kolejność zestawu.
fn kolejnosc_wykorzystania(kategorie: &mut [StanKategorii]) {
    // Ułamki porównane na krzyż, bez zaokrągleń; sortowanie stabilne zostawia remisy w kolejności.
    kategorie.sort_by(|a, b| {
        let wykorzystanie_a = i128::from(a.wydane_zl) * i128::from(b.limit_zl);
        let wykorzystanie_b = i128::from(b.wydane_zl) * i128::from(a.limit_zl);
        wykorzystanie_b.cmp(&wykorzystanie_a)
    });
}

/// Kwota limitu z pola edycji: pełne złote, spacje dozwolone; puste pole = 0 (bez limitu).
fn odczytaj_kwote(tekst: &str) -> Option<i64> {
    let cyfry: String = tekst.chars().filter(|znak| !znak.is_whitespace()).collect();
    if cyfry.is_empty() {
        return Some(0);
    }
    if !cyfry.chars().all(|znak| znak.is_ascii_digit()) {
        return None;
    }
    cyfry.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use budzet::limity::StanLimitu;

    fn stan(kategoria: &str, limit_zl: i64, wydane_zl: i64, tempo_dzis_zl: i64) -> StanKategorii {
        StanKategorii {
            kategoria: kategoria.to_string(),
            limit_zl,
            wydane_zl,
            zostalo_zl: limit_zl - wydane_zl,
            tempo_dzis_zl,
            stan: StanLimitu::WNormie,
        }
    }

    #[test]
    fn pasek_w_limicie_liczy_od_limitu() {
        assert_eq!(
            pasek(&stan("Jedzenie", 1000, 39, 900)),
            Pasek {
                wydane: 3.9,
                ponad_od: None,
                kreska: 90.0
            }
        );
        assert_eq!(
            pasek(&stan("Jedzenie", 1000, 0, 0)),
            Pasek {
                wydane: 0.0,
                ponad_od: None,
                kreska: 0.0
            }
        );
    }

    #[test]
    fn pasek_rowno_z_limitem_bez_czerwonego() {
        assert_eq!(
            pasek(&stan("Kawiarnie", 100, 100, 50)),
            Pasek {
                wydane: 100.0,
                ponad_od: None,
                kreska: 50.0
            }
        );
    }

    #[test]
    fn pasek_po_przekroczeniu_mierzy_wydane() {
        // 150 wydane przy limicie 100: limit w 2/3 paska, dalej czerwone.
        let wynik = pasek(&stan("Kawiarnie", 100, 150, 90));
        assert!((wynik.wydane - 200.0 / 3.0).abs() < 1e-9);
        assert_eq!(wynik.ponad_od, Some(wynik.wydane));
        assert!((wynik.kreska - 60.0).abs() < 1e-9);
    }

    #[test]
    fn kolejnosc_od_najbardziej_wykorzystanego() {
        let mut kategorie = vec![
            stan("Jedzenie", 1000, 100, 0),
            stan("Transport", 500, 0, 0),
            stan("Kawiarnie", 100, 150, 0),
            stan("Dom", 1500, 150, 0),
            stan("Rozrywka", 200, 100, 0),
        ];
        kolejnosc_wykorzystania(&mut kategorie);
        let nazwy: Vec<&str> = kategorie.iter().map(|k| k.kategoria.as_str()).collect();
        // Jedzenie i Dom po 10%: zostaje kolejność zestawu.
        assert_eq!(
            nazwy,
            ["Kawiarnie", "Rozrywka", "Jedzenie", "Dom", "Transport"]
        );
    }

    #[test]
    fn kwota_z_pola() {
        assert_eq!(odczytaj_kwote(""), Some(0));
        assert_eq!(odczytaj_kwote("  "), Some(0));
        assert_eq!(odczytaj_kwote("1000"), Some(1000));
        assert_eq!(odczytaj_kwote(" 1 500 "), Some(1500));
        assert_eq!(odczytaj_kwote("1\u{a0}500"), Some(1500));
        assert_eq!(odczytaj_kwote("0"), Some(0));
    }

    #[test]
    fn kwota_z_pola_bledna() {
        assert_eq!(odczytaj_kwote("abc"), None);
        assert_eq!(odczytaj_kwote("-50"), None);
        assert_eq!(odczytaj_kwote("10,50"), None);
        assert_eq!(odczytaj_kwote("99999999999999999999"), None);
    }
}
