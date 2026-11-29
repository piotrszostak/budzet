//! Kolorowa pastylka kategorii z ikoną Phosphor (licencja MIT w `ikony/LICENSE`).

use budzet::kategorie::{BEZ_KATEGORII, KATEGORIE};
use dioxus::prelude::*;

/// Nazwa koloru z `styl.css` (`--zielony-t` tło, `--zielony-x` tekst, `--zielony-p` pasek) i ikona kategorii.
pub fn wyglad(kategoria: &str) -> (&'static str, &'static str) {
    match kategoria {
        "Jedzenie" => ("zielony", include_str!("ikony/shopping-cart.svg")),
        "Transport" => ("niebieski", include_str!("ikony/car.svg")),
        "Dom" => ("braz", include_str!("ikony/house.svg")),
        "Kawiarnie" => ("pomar", include_str!("ikony/coffee.svg")),
        "Rozrywka" => ("fiolet", include_str!("ikony/ticket.svg")),
        "Zdrowie" => ("roz", include_str!("ikony/heartbeat.svg")),
        "Wypłata" => ("zolty", include_str!("ikony/money.svg")),
        _ => ("szary", include_str!("ikony/question.svg")),
    }
}

/// Dotknięcie (`on_dotknij`) służy do zmiany kategorii; bez niego pastylka jest tylko etykietą.
#[component]
pub fn Pastylka(
    kategoria: String,
    on_dotknij: Option<EventHandler<()>>,
    /// Wyróżniona, np. jako włączony filtr listy.
    #[props(default)]
    wlaczona: bool,
) -> Element {
    let (kolor, ikona) = wyglad(&kategoria);
    let klasa = match (kategoria == BEZ_KATEGORII, wlaczona) {
        (true, true) => "pastylka bez wl",
        (true, false) => "pastylka bez",
        (false, true) => "pastylka wl",
        (false, false) => "pastylka",
    };
    let styl =
        format!("--k-t: var(--{kolor}-t); --k-x: var(--{kolor}-x); --k-p: var(--{kolor}-p);");
    match on_dotknij {
        Some(on_dotknij) => rsx! {
            button {
                class: klasa,
                style: styl,
                "aria-pressed": if wlaczona { "true" },
                "aria-label": "{kategoria}",
                // Bez tego dotknięcie zabiera fokus z pola wpisu i chowa klawiaturę.
                onmousedown: |zdarzenie| zdarzenie.prevent_default(),
                onclick: move |zdarzenie| {
                    zdarzenie.stop_propagation();
                    on_dotknij.call(());
                },
                span { class: "ik", "aria-hidden": "true", dangerous_inner_html: ikona }
                "{kategoria}"
            }
        },
        None => rsx! {
            span { class: klasa, style: styl,
                span { class: "ik", "aria-hidden": "true", dangerous_inner_html: ikona }
                "{kategoria}"
            }
        },
    }
}

/// Wszystkie kategorie gotowego zestawu do wybrania jednym dotknięciem.
#[component]
pub fn WyborKategorii(on_wybierz: EventHandler<&'static str>) -> Element {
    rsx! {
        div { class: "wybor-kat",
            for kategoria in KATEGORIE {
                Pastylka {
                    key: "{kategoria}",
                    kategoria: kategoria.to_string(),
                    on_dotknij: move |_| on_wybierz.call(kategoria),
                }
            }
        }
    }
}
