//! Android: systemowe „Wstecz” chowa otwarty panel, zamiast zamykać aplikację.
//!
//! Aktywność z szablonu dx (`WryActivity` z wry) na „Wstecz” cofa historię WebView,
//! jeśli jest dokąd (`canGoBack` → `goBack`), a dopiero inaczej zamyka aplikację.
//! Dlatego przy pojawieniu się zasłony panelu dokładamy wpis historii (`pushState`);
//! „Wstecz” go zdejmuje (`popstate`), a my klikamy zasłonę – panel chowa się tak samo
//! jak po dotknięciu zasłony (animacja z `chowanie.rs`). Gdy panel zniknie inaczej
//! (zasłona, zapis, Escape), zdejmujemy wpis sami (`history.back`), ignorując ten jeden
//! `popstate`. Panele rozpoznajemy po klasie `zaslona`, więc nowy panel z zasłoną
//! dostaje „Wstecz” bez zmian tutaj. Tak samo tryb zaznaczania wpisów: „Wstecz” klika „✕”
//! w górnym pasku (po zamknięciu paneli nad nim).

use dioxus::prelude::*;

const SKRYPT: &str = r#"
    if (window.__budzetWstecz) return true;
    window.__budzetWstecz = true;
    let wpisWHistorii = false;
    let ignorujPowrot = false;
    // Chowający się panel (klasa „zamyka”) już się nie liczy jako otwarty.
    const sprawdz = () => {
        const otwarty = document.querySelector('.zaslona:not(.zamyka), .zaznaczenie-zakoncz') !== null;
        if (otwarty && !wpisWHistorii) {
            history.pushState({ panel: true }, '');
            wpisWHistorii = true;
        } else if (!otwarty && wpisWHistorii) {
            wpisWHistorii = false;
            ignorujPowrot = true;
            history.back();
        }
    };
    window.addEventListener('popstate', () => {
        if (ignorujPowrot) {
            ignorujPowrot = false;
            return;
        }
        wpisWHistorii = false;
        const zaslony = document.querySelectorAll('.zaslona:not(.zamyka)');
        const zakoncz = document.querySelector('.zaznaczenie-zakoncz');
        if (zaslony.length > 0) zaslony[zaslony.length - 1].click();
        else if (zakoncz) zakoncz.click();
    });
    new MutationObserver(sprawdz).observe(document.body, {
        childList: true, subtree: true, attributes: true, attributeFilter: ['class'],
    });
    sprawdz();
    return true;
"#;

/// Włącza chowanie paneli „Wstecz”; kolejne wywołania (np. po ponownym wejściu
/// na ekran) nic nie dokładają.
pub fn wstecz_chowa_panele() {
    spawn(async {
        let _ = document::eval(SKRYPT).join::<bool>().await;
    });
}
