//! Chowanie panelu z animacją: na czas animacji panel i zasłona dostają klasę „zamyka”
//! (`styl.css`), a właściwe zamknięcie przychodzi dopiero po niej.

use dioxus::prelude::*;

/// Trochę dłużej niż najdłuższa animacja „schowaj” w `styl.css` (0,24 s – panel nowego
/// wpisu), żeby nie uciąć jej końca.
const CZAS_CHOWANIA_MS: u32 = 250;

/// Klasa elementu: z dopiskiem „zamyka”, gdy panel właśnie się chowa.
pub fn klasa(podstawowa: &str, zamyka: bool) -> String {
    if zamyka {
        format!("{podstawowa} zamyka")
    } else {
        podstawowa.to_string()
    }
}

/// Uruchamia animację chowania, a po niej `zamknij`. Drugie wywołanie w trakcie nic nie robi.
pub fn schowaj(mut zamyka: Signal<bool>, zamknij: impl FnOnce() + 'static) {
    if *zamyka.peek() {
        return;
    }
    zamyka.set(true);
    spawn(async move {
        let _ = document::eval(&format!(
            "await new Promise((gotowe) => setTimeout(gotowe, {CZAS_CHOWANIA_MS})); return true;"
        ))
        .join::<bool>()
        .await;
        zamknij();
        zamyka.set(false);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn klasa_z_dopiskiem_tylko_przy_chowaniu() {
        assert_eq!(klasa("panel", false), "panel");
        assert_eq!(
            klasa("zaslona limit-zaslona", true),
            "zaslona limit-zaslona zamyka"
        );
    }
}
