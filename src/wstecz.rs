//! Android: systemowe „Wstecz” chowa otwarty panel, zamiast zamykać aplikację.
//!
//! Aktywność z szablonu dx (`WryActivity` z wry) na „Wstecz” cofa historię WebView,
//! jeśli jest dokąd (`canGoBack` → `goBack`), a dopiero inaczej zamyka aplikację.
//! Dlatego przy pojawieniu się zasłony panelu dokładamy wpis historii (`pushState`), po jednym
//! na każdą otwartą warstwę; „Wstecz” zdejmuje jeden (`popstate`), a my klikamy najwyższą
//! zasłonę – panel chowa się tak samo jak po dotknięciu zasłony (animacja z `chowanie.rs`).
//! Gdy warstwa zniknie inaczej (zasłona, zapis, Escape), zdejmujemy nadmiarowe wpisy sami
//! (`history.go`), ignorując ten `popstate`. Panele rozpoznajemy po klasie `zaslona`, więc nowy panel z zasłoną
//! dostaje „Wstecz” bez zmian tutaj. Tak samo tryb zaznaczania wpisów: „Wstecz” klika „✕”
//! w górnym pasku (po zamknięciu paneli nad nim).

use dioxus::prelude::*;

const SKRYPT: &str = r#"
    if (window.__budzetWstecz) return true;
    window.__budzetWstecz = true;
    // Jeden wpis historii na każdą otwartą warstwę (panel z zasłoną, tryb zaznaczania).
    // Wpisy dokładamy od razu przy otwieraniu (dotknięcie): wpis dodany później, bez dotknięcia
    // (np. po zamknięciu panelu nad zaznaczaniem), WebView pomija przy cofaniu i „Wstecz”
    // zamykało aplikację.
    let wpisy = 0;
    let ignorujPowroty = 0;
    // Chowający się panel (klasa „zamyka”) już się nie liczy jako otwarty. Panel, który
    // zastępuje inny na czas swojego otwarcia (szczegóły wpisu nad panelem dnia), ma
    // `data-warstwy="2"`: liczy się też za panel czekający pod spodem, a chowając się – już
    // tylko za niego. Inaczej wpis historii panelu, który wraca, powstawałby bez dotknięcia.
    const warstwy = () => {
        let ile = document.querySelector('.zaznaczenie-zakoncz') ? 1 : 0;
        for (const z of document.querySelectorAll('.zaslona')) {
            const waga = Number(z.dataset.warstwy || 1);
            ile += z.classList.contains('zamyka') ? waga - 1 : waga;
        }
        return ile;
    };
    const sprawdz = () => {
        const otwarte = warstwy();
        while (wpisy < otwarte) {
            history.pushState({ panel: true }, '');
            wpisy++;
        }
        if (wpisy > otwarte && ignorujPowroty === 0) {
            const ile = wpisy - otwarte;
            wpisy = otwarte;
            ignorujPowroty = 1;
            history.go(-ile);
        }
    };
    window.addEventListener('popstate', () => {
        if (ignorujPowroty > 0) {
            ignorujPowroty--;
            sprawdz();
            return;
        }
        wpisy = Math.max(0, wpisy - 1);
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
