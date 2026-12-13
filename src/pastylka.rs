//! Kolorowa pastylka kategorii z ikoną Phosphor (licencja MIT w `ikony/LICENSE`).

use budzet::kategorie::BEZ_KATEGORII;
use budzet::zestaw_kategorii::{Kategorie, ikona_svg};
use dioxus::prelude::*;
use std::rc::Rc;

/// Zestaw kategorii budżetu, udostępniany ekranom przez kontekst.
pub type ZestawKategorii = Memo<Kategorie>;

/// Okno kategorii otwierane z wyboru kategorii (panel od dołu nad bieżącym panelem).
#[derive(Debug, Clone, PartialEq)]
pub enum OknoKategorii {
    /// Nowa kategoria z wyboru – po zapisie od razu wybrana.
    Nowa,
    /// „Edytuj kategorie”: lista, a nad nią może leżeć panel jednej kategorii.
    Lista(Option<NadLista>),
}

/// Panel nad listą kategorii (osobna warstwa, więc „Wstecz” wraca do listy).
#[derive(Debug, Clone, PartialEq)]
pub enum NadLista {
    Nowa,
    Jedna(String),
}

/// Sygnały okna kategorii: które okno jest otwarte i id kategorii założonej z wyboru
/// (wybór, który otworzył „+ Nowa kategoria”, od razu ją wybiera).
#[derive(Clone, Copy)]
pub struct StanOknaKategorii {
    pub okno: Signal<Option<OknoKategorii>>,
    pub nowa: Signal<Option<String>>,
}

pub struct Wyglad {
    pub nazwa: String,
    /// Nazwa koloru z `styl.css` (`--zielony-t` tło, `--zielony-x` tekst, `--zielony-p` pasek).
    pub kolor: String,
    pub ikona: &'static str,
}

/// Nazwa do pokazania, kolor i ikona kategorii o tym id (z zestawu w kontekście).
pub fn wyglad(kategoria: &str) -> Wyglad {
    let opis = match try_consume_context::<ZestawKategorii>() {
        Some(zestaw) => zestaw.read().opis(kategoria),
        None => Kategorie::default().opis(kategoria),
    };
    Wyglad {
        nazwa: opis.nazwa,
        ikona: ikona_svg(&opis.ikona),
        kolor: opis.kolor,
    }
}

/// Zmienne CSS koloru kategorii dla `style`.
pub fn zmienne_koloru(kolor: &str) -> String {
    format!("--k-t: var(--{kolor}-t); --k-x: var(--{kolor}-x); --k-p: var(--{kolor}-p);")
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
    let Wyglad {
        nazwa,
        kolor,
        ikona,
    } = wyglad(&kategoria);
    let klasa = match (kategoria == BEZ_KATEGORII, wlaczona) {
        (true, true) => "pastylka bez wl",
        (true, false) => "pastylka bez",
        (false, true) => "pastylka wl",
        (false, false) => "pastylka",
    };
    let styl = zmienne_koloru(&kolor);
    match on_dotknij {
        Some(on_dotknij) => rsx! {
            button {
                class: klasa,
                style: styl,
                "aria-pressed": if wlaczona { "true" },
                "aria-label": "{nazwa}",
                // Bez tego dotknięcie zabiera fokus z pola wpisu i chowa klawiaturę.
                onmousedown: |zdarzenie| zdarzenie.prevent_default(),
                onclick: move |zdarzenie| {
                    zdarzenie.stop_propagation();
                    on_dotknij.call(());
                },
                span { class: "ik", "aria-hidden": "true", dangerous_inner_html: ikona }
                "{nazwa}"
            }
        },
        None => rsx! {
            span { class: klasa, style: styl,
                span { class: "ik", "aria-hidden": "true", dangerous_inner_html: ikona }
                "{nazwa}"
            }
        },
    }
}

/// Pole wpisu, które po zamknięciu okna kategorii (otwartego z wyboru) znów dostaje
/// kursor: zamknięte okno zabiera fokus ze sobą i Enter przestaje zapisywać wpis.
/// Zwrócony sygnał ustawia `onmounted` pola.
pub fn use_fokus_po_oknie_kategorii() -> Signal<Option<Rc<MountedData>>> {
    let stan = use_context::<StanOknaKategorii>();
    let pole = use_signal(|| None::<Rc<MountedData>>);
    let mut bylo_otwarte = use_signal(|| false);
    use_effect(move || {
        let otwarte = stan.okno.read().is_some();
        if *bylo_otwarte.peek()
            && !otwarte
            && let Some(pole) = pole.peek().clone()
        {
            spawn(async move {
                let _ = pole.set_focus(true).await;
            });
        }
        bylo_otwarte.set(otwarte);
    });
    pole
}

/// Kategorie zestawu do wybrania jednym dotknięciem, na końcu „+ Nowa kategoria”
/// i „Edytuj kategorie”. Kategoria założona stąd od razu zostaje wybrana.
#[component]
pub fn WyborKategorii(on_wybierz: EventHandler<String>) -> Element {
    let zestaw = use_context::<ZestawKategorii>();
    let mut stan = use_context::<StanOknaKategorii>();
    // Ten wybór otworzył „+ Nowa kategoria” i czeka na jej id.
    let mut czeka_na_nowa = use_signal(|| false);
    use_effect(move || {
        let nowa = stan.nowa.read().clone();
        if let Some(id) = nowa
            && *czeka_na_nowa.peek()
        {
            czeka_na_nowa.set(false);
            stan.nowa.set(None);
            on_wybierz.call(id);
        }
    });
    // Okno zamknięte bez zapisu: ten wybór już nie czeka.
    use_effect(move || {
        if stan.okno.read().is_none() && stan.nowa.peek().is_none() {
            czeka_na_nowa.set(false);
        }
    });
    let lista = zestaw.read().lista();
    rsx! {
        div { class: "wybor-kat",
            for opis in lista {
                Pastylka {
                    key: "{opis.id}",
                    kategoria: opis.id.clone(),
                    on_dotknij: move |_| on_wybierz.call(opis.id.clone()),
                }
            }
            button {
                class: "pastylka kat-nowa",
                onmousedown: |zdarzenie| zdarzenie.prevent_default(),
                onclick: move |zdarzenie| {
                    zdarzenie.stop_propagation();
                    czeka_na_nowa.set(true);
                    stan.okno.set(Some(OknoKategorii::Nowa));
                },
                "+ Nowa kategoria"
            }
            button {
                class: "pastylka kat-edytuj",
                onmousedown: |zdarzenie| zdarzenie.prevent_default(),
                onclick: move |zdarzenie| {
                    zdarzenie.stop_propagation();
                    stan.okno.set(Some(OknoKategorii::Lista(None)));
                },
                "✎ Edytuj kategorie"
            }
        }
    }
}
