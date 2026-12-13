//! Telefon: panel wysuwany od dołu zamyka się ściągnięciem palcem w dół za górny pas
//! (kreska-uchwyt i tytuł panelu). Panel jedzie za palcem, zasłona przygasa razem z nim;
//! po ⅓ wysokości albo szybkim ruchu skrypt klika zasłonę – dalej jak po jej dotknięciu
//! (animacja z `chowanie.rs` rusza z miejsca, w którym panel puszczono, „Wstecz” zdejmuje
//! wpis historii sam). Krótszy ruch – panel wraca na miejsce.
//!
//! Całość liczy skrypt: ruch palca nie przechodzi do Rusta (częste zdarzenia zacinają
//! telefon). Mysz pominięta – na komputerze zostają Esc i zasłona. Panele rozpoznawane
//! po klasie `panel`, więc nowy panel z uchwytem dostaje gest bez zmian tutaj.

use dioxus::prelude::*;

const SKRYPT: &str = r#"
    if (window.__budzetSciaganie) return true;
    window.__budzetSciaganie = true;
    const POWROT_MS = 180;
    const bezRuchu = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
    let ciag = null;
    // Panel na całą szerokość przy dolnej krawędzi (okno limitów na komputerze stoi na środku).
    const przyDole = (panel) => {
        const r = panel.getBoundingClientRect();
        return r.left <= 1 && r.right >= innerWidth - 1 && r.bottom >= innerHeight - 1;
    };
    const wierzchniaZaslona = () => {
        const zaslony = document.querySelectorAll('.zaslona:not(.zamyka)');
        return zaslony.length ? zaslony[zaslony.length - 1] : null;
    };
    const ustaw = (dy) => {
        ciag.panel.style.transform = `translateY(${dy}px)`;
        if (ciag.zaslona) ciag.zaslona.style.opacity = String(1 - dy / ciag.wysokosc);
    };
    const wyczysc = (panel, zaslona) => {
        for (const el of [panel, zaslona]) {
            if (!el) continue;
            el.style.transition = '';
            el.style.transform = '';
            el.style.opacity = '';
        }
    };
    document.addEventListener('pointerdown', (e) => {
        if (e.pointerType === 'mouse' || ciag) return;
        const pas = e.target.closest('.uchwyt, .panel > h4, .kat-gora');
        if (!pas || e.target.closest('input, textarea, select, button, a')) return;
        const panel = pas.closest('.panel');
        if (!panel || panel.classList.contains('zamyka') || panel.scrollTop > 0 || !przyDole(panel)) return;
        ciag = {
            panel, zaslona: wierzchniaZaslona(), id: e.pointerId, y: e.clientY, dy: 0,
            czas: e.timeStamp, wysokosc: panel.getBoundingClientRect().height, rusza: false,
        };
    });
    document.addEventListener('pointermove', (e) => {
        if (!ciag || e.pointerId !== ciag.id) return;
        const dy = Math.max(0, e.clientY - ciag.y);
        if (!ciag.rusza) {
            if (dy < 6) return;
            ciag.rusza = true;
            try { ciag.panel.setPointerCapture(e.pointerId); } catch (_) { /* dotyk już skończony */ }
            // Ruch bez animacji otwarcia w tle i bez dojazdu z poprzedniego powrotu.
            ciag.panel.style.animation = 'none';
            ciag.panel.style.transition = 'none';
            if (ciag.zaslona) { ciag.zaslona.style.animation = 'none'; ciag.zaslona.style.transition = 'none'; }
        }
        ciag.dy = dy;
        ustaw(dy);
    });
    const koniec = (e) => {
        if (!ciag || e.pointerId !== ciag.id) return;
        const { panel, zaslona, dy, czas, wysokosc, rusza } = ciag;
        ciag = null;
        if (!rusza) return;
        // Ostatnie położenie z ruchu, nie z końca: przerwany dotyk (pointercancel) bywa z położeniem 0.
        const szybko = dy > 20 && dy / Math.max(1, e.timeStamp - czas) > 0.5;
        // Wbudowana animacja zostaje wyłączona: przywrócenie jej puściłoby wysuwanie od nowa.
        if (dy > wysokosc / 3 || szybko) {
            panel.style.transition = '';
            if (zaslona) { zaslona.style.transition = ''; zaslona.click(); }
            // Gdy Rust doda klasę „zamyka”, włączamy animację z powrotem – chowanie rusza
            // od bieżącego przesunięcia i przezroczystości. Bez „zamyka” po 400 ms panel wraca.
            const wlacz = () => {
                panel.style.animation = '';
                if (zaslona) zaslona.style.animation = '';
            };
            const obserwator = new MutationObserver(() => {
                if (!panel.classList.contains('zamyka')) return;
                obserwator.disconnect();
                wlacz();
            });
            obserwator.observe(panel, { attributes: true, attributeFilter: ['class'] });
            setTimeout(() => {
                obserwator.disconnect();
                if (panel.isConnected && !panel.classList.contains('zamyka')) wyczysc(panel, zaslona);
            }, 400);
            return;
        }
        if (bezRuchu()) { wyczysc(panel, zaslona); return; }
        const przejscie = `${POWROT_MS}ms cubic-bezier(.2, .8, .2, 1)`;
        panel.style.transition = `transform ${przejscie}`;
        panel.style.transform = 'translateY(0)';
        if (zaslona) { zaslona.style.transition = `opacity ${przejscie}`; zaslona.style.opacity = '1'; }
        setTimeout(() => wyczysc(panel, zaslona), POWROT_MS + 20);
    };
    document.addEventListener('pointerup', koniec);
    document.addEventListener('pointercancel', koniec);
    return true;
"#;

/// Włącza ściąganie paneli palcem; kolejne wywołania nic nie dokładają.
pub fn sciaganie_paneli() {
    spawn(async {
        let _ = document::eval(SKRYPT).join::<bool>().await;
    });
}
