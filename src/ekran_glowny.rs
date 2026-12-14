use budzet::budzet::{Budzet, DecyzjaDubla};
use budzet::czas_lokalny::{self, teraz};
use budzet::data::Data;
use budzet::duble::MozliwyDubel;
use budzet::folder_wyciagow::{nowe_pliki, odloz_wczytany, przygotuj};
use budzet::kategorie::{KATEGORIE, PamiecKategorii};
use budzet::kopie::zrob_kopie_dnia;
use budzet::limity::Limity;
use budzet::lista::{kategorie_miesiaca, komentarz_w_wierszu, wpisy_listy};
use budzet::magazyn::{dokoncz_zapis_urzadzenia, dopisz, wczytaj_folder};
use budzet::plik_danych::{Czas, Zmiana};
use budzet::podsumowanie::{podsumuj_miesiac, zapis_kwoty, zapis_kwoty_wiersza};
use budzet::scalanie::ZapisanyWpis;
use budzet::szybki_wpis::{BladWpisu, Linia, Wpis, linijka_wpisu, rozbierz_linie};
use budzet::wczytanie_wyciagu::{
    WynikWczytania, komentarz_z_notatki, opis_z_banku, surowa_nazwa, uprosc_nazwe,
};
use budzet::wyciag::{BladWyciagu, OdczytanyWyciag};
use std::collections::HashSet;
use std::rc::Rc;

use budzet::folder::Folder;

use dioxus::prelude::*;

use crate::chowanie::{klasa, schowaj};
use crate::ekran_duble::{PanelDubli, PanelSzczegolow, PasekDubli, biezaca_para};
use crate::ekran_kategorie::{NowyOpis, PanelKategorii, PanelListyKategorii};
use crate::ekran_limity::KartaLimitow;
use crate::ekran_podsumowanie::{KartaPodsumowania, ZostaloWLimitach};
use crate::ekran_wykresy::{KartaWykresow, PanelDnia};
use crate::ekran_zaznaczanie::{
    DoCofniecia, PRZYTRZYMANIE, PanelKategoriiZaznaczonych, PasekZaznaczenia,
};
use crate::pastylka::{
    NadLista, OknoKategorii, Pastylka, StanOknaKategorii, WyborKategorii,
    use_fokus_po_oknie_kategorii,
};

const NAZWY_KART: [&str; 3] = ["Limity", "Wpisy", "Podsumowanie"];
/// Numer karty „Wpisy” – tylko na niej telefon pokazuje pływający „+”.
const KARTA_WPISY: usize = 1;

/// Przesuwanie kart na telefonie: dotyk w poziomie prowadzi karty za palcem, po puszczeniu
/// dociągają w 0,15 s do najbliższej albo następnej (gdy przesunięte o 1/5 szerokości
/// albo szybkim ruchem). Pionowe przewijanie zostaje przeglądarce (`touch-action: pan-y`).
/// Na komputerze karty stoją obok siebie, więc nie ma czego przesuwać.
const PRZESUWANIE_KART: &str = r#"
    const CZAS = 150;
    let animacja = 0, obecna = 0, dotyk = null, zgloszona = 0;
    const zglos = (numer) => { if (numer !== zgloszona) { zgloszona = numer; dioxus.send(numer); } };
    const karty = () => document.querySelector('.karty');
    const ileKart = (el) => el.children.length;
    function przesun(el, numer) {
        obecna = Math.max(0, Math.min(ileKart(el) - 1, numer));
        zglos(obecna);
        cancelAnimationFrame(animacja);
        const od = el.scrollLeft, roznica = obecna * el.clientWidth - od, start = performance.now();
        const krok = (teraz) => {
            const t = Math.min(1, (teraz - start) / CZAS);
            el.scrollLeft = od + roznica * (1 - Math.pow(1 - t, 3));
            if (t < 1) animacja = requestAnimationFrame(krok);
        };
        animacja = requestAnimationFrame(krok);
    }
    window.budzetPokazKarte = (numer) => { const el = karty(); if (el) przesun(el, numer); };
    window.addEventListener('resize', () => {
        const el = karty();
        if (el) el.scrollLeft = obecna * el.clientWidth;
    });
    document.addEventListener('pointerdown', (e) => {
        const el = e.target.closest('.karty');
        if (!el || e.pointerType === 'mouse' || el.scrollWidth <= el.clientWidth) return;
        cancelAnimationFrame(animacja);
        dotyk = { el, id: e.pointerId, x: e.clientX, y: e.clientY, ostatniX: e.clientX, lewo: el.scrollLeft, czas: e.timeStamp, poziomo: null };
    });
    document.addEventListener('pointermove', (e) => {
        if (!dotyk || e.pointerId !== dotyk.id) return;
        const dx = e.clientX - dotyk.x, dy = e.clientY - dotyk.y;
        if (dotyk.poziomo === null) {
            if (Math.abs(dx) < 8 && Math.abs(dy) < 8) return;
            dotyk.poziomo = Math.abs(dx) > Math.abs(dy);
            if (!dotyk.poziomo) { dotyk = null; return; }
            // Przechwycenie: puszczenie palca nie „kliknie” wpisu, nad którym zaczął się ruch.
            dotyk.el.setPointerCapture(e.pointerId);
        }
        dotyk.ostatniX = e.clientX;
        dotyk.el.scrollLeft = dotyk.lewo - dx;
        zglos(Math.round(dotyk.el.scrollLeft / dotyk.el.clientWidth));
    });
    const koniec = (e) => {
        if (!dotyk || e.pointerId !== dotyk.id) return;
        const { el, poziomo, x, ostatniX, czas, lewo } = dotyk;
        dotyk = null;
        if (!poziomo) return;
        // Ostatnie położenie z ruchu, nie z końca: telefon potrafi przerwać dotyk
        // (pointercancel) z położeniem 0, co wyglądało jak ruch zawsze w lewo.
        const dx = ostatniX - x;
        const szybko = Math.abs(dx) / Math.max(1, e.timeStamp - czas) > 0.4;
        const daleko = Math.abs(dx) > el.clientWidth / 5;
        const z = Math.round(lewo / el.clientWidth);
        przesun(el, daleko || szybko ? z - Math.sign(dx) : z);
    };
    document.addEventListener('pointerup', koniec);
    document.addEventListener('pointercancel', koniec);
    await new Promise(() => {});
"#;

#[component]
pub fn EkranGlowny(folder: String, urzadzenie: String) -> Element {
    let folder = use_signal(|| crate::otworz_folder(&folder));
    let mut komunikaty = use_signal(Vec::<String>::new);
    // „Dziś” liczone od nowa przy każdym odświeżeniu (`use_odswiezanie`), nie tylko przy starcie.
    let dzis = use_signal(czas_lokalny::dzisiaj);
    let dzisiaj = dzis();
    let budzet =
        use_signal(|| otworz_budzet(&**folder.peek(), &urzadzenie, *dzis.peek(), komunikaty));
    let zestaw_kategorii = use_memo(move || budzet.read().kategorie().clone());
    use_context_provider(|| zestaw_kategorii);
    let mut okno_kategorii = use_signal(|| None::<OknoKategorii>);
    let mut nowa_kategoria = use_signal(|| None::<String>);
    use_context_provider(|| StanOknaKategorii {
        okno: okno_kategorii,
        nowa: nowa_kategoria,
    });
    // Panel kategorii leży nad innym panelem, więc chowa się niezależnie od nich;
    // panel jednej kategorii leży jeszcze nad listą kategorii.
    let zamyka_kategorie = use_signal(|| false);
    let zamyka_nad_lista = use_signal(|| false);
    // Nowa kategoria: zapis i jej id (`None`, gdy nazwa zła albo zapis się nie udał).
    let dodaj_kategorie = move |nowy: NowyOpis| -> Option<String> {
        let mut id = None;
        let zapisane = wykonaj(budzet, folder, komunikaty, |budzet, czas| {
            match budzet.dodaj_kategorie(&nowy.nazwa, &nowy.ikona, &nowy.kolor, czas) {
                Ok((zmiany, nowe_id)) => {
                    id = Some(nowe_id);
                    zmiany
                }
                Err(_) => Vec::new(),
            }
        });
        id.filter(|_| zapisane)
    };
    // Ostatnio wczytany wyciąg – pasek „Wczytano N · Cofnij”.
    let mut wczytany = use_signal(|| None::<WynikWczytania>);
    // Udostępniony plik, który nie jest wyciągiem – ten sam ciemny pasek na dole.
    let mut blad_pliku = use_signal(|| None::<String>);
    // Ostatnie usunięcie albo połączenie – pasek „… · Cofnij”; nowsze wczytanie wyciągu go zastępuje.
    let mut usuniety = use_signal(|| None::<DoCofniecia>);
    // Id zaznaczonych wpisów (tryb zaznaczania, gdy niepuste), w kolejności zaznaczenia.
    let mut zaznaczone = use_signal(Vec::<String>::new);
    // Panel wyboru kategorii dla zaznaczonych wpisów.
    let mut kategoria_zaznaczonych = use_signal(|| false);
    let mut przelacz_zaznaczenie = move |id: String| {
        let mut lista = zaznaczone.write();
        match lista.iter().position(|zaznaczony| *zaznaczony == id) {
            Some(miejsce) => {
                lista.remove(miejsce);
            }
            None => lista.push(id),
        }
    };
    use_hook(move || {
        let mut skrypt = document::eval(PRZYTRZYMANIE);
        spawn(async move {
            while let Ok(id) = skrypt.recv::<String>().await {
                przelacz_zaznaczenie(id);
            }
        });
    });
    use_effect(move || {
        if wczytany.read().is_some() {
            usuniety.set(None);
        }
    });
    let mut miesiac = use_signal(|| dzisiaj.przesun_miesiac(0));
    use_odswiezanie(folder, budzet, komunikaty, wczytany, dzis, miesiac);
    use_udostepnione(folder, budzet, komunikaty, wczytany, blad_pliku, miesiac);
    use_hook(crate::sciaganie::sciaganie_paneli);
    #[cfg(target_os = "android")]
    use_hook(crate::wstecz::wstecz_chowa_panele);
    let wpisy = use_memo(move || {
        budzet
            .read()
            .wpisy()
            .iter()
            .map(|zapisany| zapisany.wpis.clone())
            .collect::<Vec<Wpis>>()
    });
    let pamiec = use_memo(move || budzet.read().pamiec().clone());
    let limity = use_memo(move || {
        let ogladany = miesiac();
        budzet.read().limity_na(ogladany.rok, ogladany.miesiac)
    });
    let mut panel_otwarty = use_signal(|| false);
    // Otwarty panel właśnie się chowa (animacja); naraz otwarty jest najwyżej jeden.
    let zamyka = use_signal(|| false);
    let mut filtr = use_signal(|| None::<String>);
    // Id wpisu, któremu zmieniamy kategorię (id, nie pozycja: odświeżanie może przesunąć listę).
    // Id wpisu otwartego dotknięciem: nazwa do poprawy i opis z banku.
    let mut otwarty_wpis = use_signal(|| None::<String>);
    // Dzień dotknięty w kalendarzu: panel z jego wydatkami.
    let mut otwarty_dzien = use_signal(|| None::<Data>);
    // Id wydatku dotkniętego w wykresach albo w panelu dnia: szczegóły bez edycji.
    // Panel dnia czeka pod spodem i wraca po zamknięciu szczegółów.
    let mut szczegoly = use_signal(|| None::<String>);
    let pokaz_szczegoly = move |miejsce: usize| {
        let id = budzet
            .read()
            .wpisy()
            .get(miejsce)
            .map(|zapisany| zapisany.id.clone());
        szczegoly.set(id);
    };
    let zapisany_po_id = move |id: &str| {
        budzet
            .read()
            .wpisy()
            .iter()
            .find(|zapisany| zapisany.id == id)
            .cloned()
    };
    // Przegląd dubli: decyzje tego przeglądu (do „Cofnij” i licznika „1 z 3”) i para,
    // do której wróciło „Cofnij”.
    let duble = use_memo(move || budzet.read().mozliwe_duble());
    let mut przeglad_dubli = use_signal(|| false);
    let mut decyzje_dubli = use_signal(Vec::<(MozliwyDubel, DecyzjaDubla)>::new);
    let mut cofnieta_para = use_signal(|| None::<MozliwyDubel>);
    let biezacy_dubel = biezaca_para(&duble.read(), cofnieta_para.read().as_ref());
    let para_dubli = biezacy_dubel.as_ref().and_then(|para| {
        Some((
            zapisany_po_id(&para.reczny)?,
            zapisany_po_id(&para.z_wyciagu)?,
        ))
    });
    let przejrzane_duble = decyzje_dubli.read().len();
    let panel_nad_lista = panel_otwarty()
        || otwarty_wpis.read().is_some()
        || otwarty_dzien.read().is_some()
        || szczegoly.read().is_some()
        || przeglad_dubli()
        || kategoria_zaznaczonych()
        || okno_kategorii.read().is_some();
    let mut zdecyduj = move |para: MozliwyDubel, ten_sam: bool| {
        let mut decyzja = None;
        let zapisany = wykonaj(budzet, folder, komunikaty, |budzet, czas| {
            let wynik = match ten_sam {
                true => budzet.ten_sam(&para, czas),
                false => Some(budzet.rozne(&para, czas)),
            };
            let (zmiany, zrobiona) = wynik.unzip();
            decyzja = zrobiona;
            zmiany.unwrap_or_default()
        });
        if let (true, Some(decyzja)) = (zapisany, decyzja) {
            decyzje_dubli.write().push((para, decyzja));
            cofnieta_para.set(None);
        }
    };
    let mut cofnij_dubel = move || {
        let Some((para, decyzja)) = decyzje_dubli.write().pop() else {
            return;
        };
        if wykonaj(budzet, folder, komunikaty, |budzet, czas| {
            budzet.cofnij_decyzje(&decyzja, czas)
        }) {
            cofnieta_para.set(Some(para));
        } else {
            decyzje_dubli.write().push((para, decyzja));
        }
    };
    // Na telefonie karty przesuwa się w bok; na komputerze stoją obok siebie i zakładki są ukryte.
    let mut aktywna_karta = use_signal(|| 0_usize);
    // Przesuwanie kart: własne (palec prowadzi, po puszczeniu 0,15 s), bo przewijania
    // przeglądarki z dociąganiem nie da się przyspieszyć (docs/decyzje.md, 2026-11-30).
    // Skrypt zgłasza numer karty tylko przy zmianie – nasłuch „onscroll” przekazywał do Rusta
    // każde przewinięcie (także pionowe w karcie), co na telefonie zacinało przewijanie.
    use_hook(move || {
        let mut skrypt = document::eval(PRZESUWANIE_KART);
        spawn(async move {
            while let Ok(numer) = skrypt.recv::<usize>().await {
                if numer < NAZWY_KART.len() {
                    aktywna_karta.set(numer);
                }
            }
        });
    });
    let pokaz_karte = move |numer: usize| {
        document::eval(&format!("window.budzetPokazKarte({numer})"));
    };
    // Klawisz N = nowy wpis (poza polami tekstowymi); słuchamy na całym dokumencie,
    // bo zdarzenia klawiatury w Dioxusie dochodzą tylko do elementu z fokusem.
    use_hook(move || {
        let mut klawisze = document::eval(
            r#"
            document.addEventListener('keydown', (e) => {
                if (e.ctrlKey || e.metaKey || e.altKey || e.target.closest('input, textarea')
                    || document.querySelector('[role=dialog]')) return;
                if (e.key === 'n' || e.key === 'N') {
                    e.preventDefault();
                    dioxus.send('n');
                } else if (e.key === 'Escape') {
                    dioxus.send('esc');
                }
            });
            await new Promise(() => {});
            "#,
        );
        spawn(async move {
            while let Ok(klawisz) = klawisze.recv::<String>().await {
                match klawisz.as_str() {
                    "esc" => zaznaczone.write().clear(),
                    _ if otwarty_wpis().is_none() && otwarty_dzien().is_none() => {
                        panel_otwarty.set(true)
                    }
                    _ => {}
                }
            }
        });
    });
    let ogladany = miesiac();
    // Zaznaczone, które dalej są w budżecie (synchronizacja mogła któryś usunąć).
    let zaznaczone_teraz: Vec<String> = zaznaczone
        .read()
        .iter()
        .filter(|id| {
            budzet
                .read()
                .wpisy()
                .iter()
                .any(|zapisany| zapisany.id == **id)
        })
        .cloned()
        .collect();
    let zaznaczanie = !zaznaczone_teraz.is_empty();
    let para_zaznaczonych = budzet.read().para_z_zaznaczonych(&zaznaczone_teraz);

    let podsumowanie = podsumuj_miesiac(&wpisy.read(), ogladany.rok, ogladany.miesiac);
    let kolejnosc_kategorii: Vec<String> = zestaw_kategorii
        .read()
        .lista()
        .into_iter()
        .map(|opis| opis.id)
        .collect();
    let kolejnosc_kategorii: Vec<&str> = kolejnosc_kategorii.iter().map(String::as_str).collect();
    let kategorie_filtra = kategorie_miesiaca(
        &wpisy.read(),
        ogladany.rok,
        ogladany.miesiac,
        &kolejnosc_kategorii,
    );
    // Filtr kategorii, której w tym miesiącu nie ma, nie chowa całej listy.
    let filtr_teraz = filtr().filter(|kategoria| kategorie_filtra.contains(kategoria));
    let wpisy_miesiaca: Vec<(usize, Wpis)> = wpisy_listy(
        &wpisy.read(),
        ogladany.rok,
        ogladany.miesiac,
        filtr_teraz.as_deref(),
    )
    .into_iter()
    .map(|indeks| (indeks, wpisy.read()[indeks].clone()))
    .collect();
    let suma_widocznych_dnia = |data: Data| {
        wpisy_miesiaca
            .iter()
            .filter(|(_, wpis)| wpis.data == data)
            .map(|(_, wpis)| wpis.kwota_zl)
            .sum::<i64>()
    };

    rsx! {
        div { class: "ekran",
            if !komunikaty.read().is_empty() {
                div { class: "komunikat", role: "alert",
                    for (numer , tresc) in komunikaty.read().iter().enumerate() {
                        p { key: "{numer}", "{tresc}" }
                    }
                    button {
                        "aria-label": "Zamknij komunikat",
                        onclick: move |_| komunikaty.write().clear(),
                        "×"
                    }
                }
            }
            header { class: "naglowek",
                span { class: "tytul", role: "img", "aria-label": "budżet", "bu" span { class: "z-kreslone", "z" } "et" }
                if zaznaczanie {
                    PasekZaznaczenia {
                        liczba: zaznaczone_teraz.len(),
                        on_zakoncz: move |_| zaznaczone.write().clear(),
                        on_kategoria: move |_| kategoria_zaznaczonych.set(true),
                        mozna_polaczyc: para_zaznaczonych.is_some(),
                        on_ten_sam: {
                            let para = para_zaznaczonych.clone();
                            move |_| {
                                let Some(para) = para.clone() else { return };
                                let mut decyzja = None;
                                if wykonaj(budzet, folder, komunikaty, |budzet, czas| {
                                    let (zmiany, zrobiona) = budzet.ten_sam(&para, czas).unzip();
                                    decyzja = zrobiona;
                                    zmiany.unwrap_or_default()
                                }) {
                                    wczytany.set(None);
                                    blad_pliku.set(None);
                                    usuniety.set(decyzja.map(DoCofniecia::Polaczone));
                                    zaznaczone.write().clear();
                                }
                            }
                        },
                        on_usun: {
                            let ids = zaznaczone_teraz.clone();
                            move |_| {
                                let ids = ids.clone();
                                let mut usuniete = Vec::new();
                                if wykonaj(budzet, folder, komunikaty, |budzet, czas| {
                                    let (zmiany, wpisy) = budzet.usun_wpisy(&ids, czas);
                                    usuniete = wpisy;
                                    zmiany
                                }) {
                                    wczytany.set(None);
                                    blad_pliku.set(None);
                                    usuniety.set(
                                        Some(usuniete)
                                            .filter(|wpisy| !wpisy.is_empty())
                                            .map(DoCofniecia::Usuniete),
                                    );
                                    zaznaczone.write().clear();
                                }
                            }
                        },
                    }
                } else {
                div { class: "miesiac",
                    button {
                        "aria-label": "Poprzedni miesiąc",
                        onclick: move |_| miesiac.set(ogladany.przesun_miesiac(-1)),
                        "‹"
                    }
                    span { "{ogladany.nazwa_miesiaca()} {ogladany.rok}" }
                    button {
                        "aria-label": "Następny miesiąc",
                        onclick: move |_| miesiac.set(ogladany.przesun_miesiac(1)),
                        "›"
                    }
                }
                }
            }
            nav { class: "zakladki",
                for (numer, nazwa) in NAZWY_KART.iter().enumerate() {
                    button {
                        key: "{nazwa}",
                        class: if numer == aktywna_karta() { "wl" },
                        onclick: move |_| pokaz_karte(numer),
                        "{nazwa}"
                    }
                }
            }
            div {
                class: "karty",
                section {
                    class: "karta-limity",
                    KartaPodsumowania { wpisy, miesiac: ogladany, dzisiaj, limity }
                    ZostaloWLimitach { wpisy, miesiac: ogladany, dzisiaj, limity }
                    KartaLimitow {
                        wpisy,
                        miesiac: ogladany,
                        dzisiaj,
                        limity,
                        on_zapisz: move |kwoty: Vec<(String, i64)>| {
                            wykonaj(budzet, folder, komunikaty, move |budzet, czas| {
                                let obecne = budzet.limity_na(ogladany.rok, ogladany.miesiac);
                                kwoty
                                    .iter()
                                    .filter(|(kategoria, kwota)| obecne.kwota(kategoria).unwrap_or(0) != *kwota)
                                    .flat_map(|(kategoria, kwota)| {
                                        budzet.ustaw_limit(ogladany.rok, ogladany.miesiac, kategoria, *kwota, czas)
                                    })
                                    .collect()
                            });
                        },
                    }
                }
                section {
                    class: "karta-wpisy",
                    div { class: "mini liczba",
                        span { "Wydatki " strong { {zapis_kwoty(podsumowanie.wydatki_zl)} } }
                        span { "Bilans " strong { {zapis_kwoty(podsumowanie.bilans_zl)} } }
                    }
                    div { class: if zaznaczanie { "lista zaznaczanie" } else { "lista" },
                        div { class: "lista-gora",
                            h2 { "Wpisy" }
                            button {
                                class: "nowy-wpis",
                                onclick: move |_| panel_otwarty.set(true),
                                "+ Nowy wpis"
                                kbd { "N" }
                            }
                        }
                        if !duble.read().is_empty() {
                            PasekDubli {
                                liczba: duble.read().len(),
                                on_przejrzyj: move |_| {
                                    decyzje_dubli.write().clear();
                                    cofnieta_para.set(None);
                                    przeglad_dubli.set(true);
                                },
                            }
                        }
                        if kategorie_filtra.len() > 1 {
                            div { class: "filtr",
                                for kategoria in kategorie_filtra.iter().cloned() {
                                    Pastylka {
                                        key: "{kategoria}",
                                        kategoria: kategoria.clone(),
                                        wlaczona: filtr_teraz.as_ref() == Some(&kategoria),
                                        on_dotknij: move |_| {
                                            zaznaczone.write().clear();
                                            let wlaczona = filtr.read().as_ref() == Some(&kategoria);
                                            filtr.set((!wlaczona).then(|| kategoria.clone()));
                                        },
                                    }
                                }
                            }
                        }
                        if wpisy_miesiaca.is_empty() {
                            p { class: "pusto", "Brak wpisów w tym miesiącu. Dotknij „+”, żeby dodać pierwszy." }
                        }
                        for (pozycja, (indeks, wpis)) in wpisy_miesiaca.iter().enumerate() {
                            if pozycja == 0 || wpisy_miesiaca[pozycja - 1].1.data != wpis.data {
                                div { class: "dzien",
                                    span { {wpis.data.etykieta(dzisiaj)} }
                                    span { class: "liczba", {zapis_kwoty(suma_widocznych_dnia(wpis.data))} }
                                }
                            }
                            {
                                let id = budzet.read().wpisy()[*indeks].id.clone();
                                rsx! {
                                    WierszWpisu {
                                        key: "{id}",
                                        id: id.clone(),
                                        wpis: wpis.clone(),
                                        komentarz: komentarz_w_wierszu(&budzet.read().wpisy()[*indeks]).map(str::to_string),
                                        zaznaczony: zaznaczone_teraz.contains(&id),
                                        zaznaczanie,
                                        on_otworz: {
                                            let id = id.clone();
                                            move |_| otwarty_wpis.set(Some(id.clone()))
                                        },
                                        on_zaznacz: move |_| przelacz_zaznaczenie(id.clone()),
                                    }
                                }
                            }
                        }
                    }
                }
                section {
                    class: "karta-podsumowanie",
                    KartaWykresow {
                        wpisy,
                        miesiac: ogladany,
                        dzisiaj,
                        on_dzien: move |data| otwarty_dzien.set(Some(data)),
                        on_wpis: pokaz_szczegoly,
                    }
                }
            }
            // Pływający „+” tylko na ekranie Wpisy; znika i pojawia się od razu przy zmianie karty.
            if aktywna_karta() == KARTA_WPISY {
                button {
                    class: "plus",
                    "aria-label": "Nowy wpis",
                    onclick: move |_| panel_otwarty.set(true),
                    "+"
                }
            }
            if panel_otwarty() {
                div { class: klasa("zaslona", zamyka()), onclick: move |_| schowaj(zamyka, move || panel_otwarty.set(false)) }
                PanelWpisu {
                    zamyka: zamyka(),
                    dzisiaj,
                    pamiec,
                    on_zapisz: move |(Linia { wpis, komentarz }, zapamietaj): (Linia, bool)| {
                        let data = wpis.data;
                        let zapisany = wykonaj(budzet, folder, komunikaty, move |budzet, czas| {
                            let mut zmiany = Vec::new();
                            if zapamietaj {
                                zmiany.extend(budzet.zapamietaj_kategorie(&wpis.nazwa, &wpis.kategoria, czas));
                            }
                            zmiany.extend(budzet.dodaj_wpis_z_notatka(wpis, komentarz, czas));
                            zmiany
                        });
                        if zapisany {
                            // Wpis z innego miesiąca: pokazujemy jego miesiąc, żeby nie „zniknął”.
                            miesiac.set(data.przesun_miesiac(0));
                            schowaj(zamyka, move || panel_otwarty.set(false));
                        }
                    },
                    on_zamknij: move |_| schowaj(zamyka, move || panel_otwarty.set(false)),
                    on_wyciag: move |(plik, wyciag): (String, OdczytanyWyciag)| {
                        let mut wynik = None;
                        let zapisany = wykonaj(budzet, folder, komunikaty, |budzet, czas| {
                            let (zmiany, podsumowanie) = budzet.wczytaj_wyciag(&wyciag, &plik, czas);
                            wynik = Some(podsumowanie);
                            zmiany
                        });
                        if zapisany {
                            miesiac.set(wyciag.do_.przesun_miesiac(0));
                            wczytany.set(wynik);
                            schowaj(zamyka, move || panel_otwarty.set(false));
                        }
                    },
                }
            }
            // Nad otwartym panelem pasek zasłaniałby jego przyciski (np. „Różne”, „Zamknij”); wraca po zamknięciu.
            if let Some(do_cofniecia) = usuniety().filter(|_| !panel_nad_lista) {
                div { class: "pasek-wyciagu", role: "status",
                    div { class: "pasek-tekst",
                        strong { {do_cofniecia.tekst()} }
                    }
                    button {
                        class: "pasek-cofnij",
                        onclick: move |_| {
                            let do_cofniecia = do_cofniecia.clone();
                            if wykonaj(budzet, folder, komunikaty, move |budzet, czas| match &do_cofniecia {
                                DoCofniecia::Usuniete(usuniete) => budzet.przywroc_wpisy(usuniete, czas),
                                DoCofniecia::Polaczone(decyzja) => budzet.cofnij_decyzje(decyzja, czas),
                                DoCofniecia::Kategoria(opis) => budzet.przywroc_kategorie(opis, czas),
                                DoCofniecia::ZmianaKategorii(zmienione) => {
                                    budzet.cofnij_zmiane_kategorii(zmienione, czas)
                                }
                            }) {
                                usuniety.set(None);
                            }
                        },
                        "Cofnij"
                    }
                    button {
                        class: "pasek-zamknij",
                        "aria-label": "Zamknij pasek",
                        onclick: move |_| usuniety.set(None),
                        "×"
                    }
                }
            }
            if let Some(wynik) = wczytany().filter(|_| !panel_nad_lista && usuniety.read().is_none()) {
                div { class: "pasek-wyciagu", role: "status",
                    div { class: "pasek-tekst",
                        strong { {tekst_wczytania(&wynik)} }
                        if let Some(pominiete) = tekst_pominietych(&wynik) {
                            span { "{pominiete}" }
                        }
                    }
                    if wynik.dodane > 0 {
                        button {
                            class: "pasek-cofnij",
                            onclick: move |_| {
                                let id = wynik.id_wyciagu.clone();
                                if wykonaj(budzet, folder, komunikaty, move |budzet, czas| {
                                    budzet.cofnij_wyciag(&id, czas)
                                }) {
                                    wczytany.set(None);
                                }
                            },
                            "Cofnij"
                        }
                    }
                    button {
                        class: "pasek-zamknij",
                        "aria-label": "Zamknij pasek",
                        onclick: move |_| wczytany.set(None),
                        "×"
                    }
                }
            }
            // Nowsze wczytanie (np. z folderu „Wyciągi”) zasłania błąd; pasek jest jeden.
            if let Some(tresc) = blad_pliku().filter(|_| wczytany.read().is_none() && usuniety.read().is_none() && !panel_nad_lista) {
                div { class: "pasek-wyciagu", role: "alert",
                    div { class: "pasek-tekst",
                        strong { "{tresc}" }
                    }
                    button {
                        class: "pasek-zamknij",
                        "aria-label": "Zamknij pasek",
                        onclick: move |_| blad_pliku.set(None),
                        "×"
                    }
                }
            }
            if let Some(zapisany) = otwarty_wpis().and_then(|id| zapisany_po_id(&id)) {
                div { class: klasa("zaslona", zamyka()), onclick: move |_| schowaj(zamyka, move || otwarty_wpis.set(None)) }
                PanelOtwartegoWpisu {
                    zamyka: zamyka(),
                    zapisany: zapisany.clone(),
                    dzisiaj,
                    on_zapisz: {
                        let id = zapisany.id.clone();
                        move |Linia { wpis, komentarz }: Linia| {
                        let id = id.clone();
                        if wykonaj(budzet, folder, komunikaty, move |budzet, czas| {
                            budzet.edytuj_wpis(&id, wpis.kwota_zl, &wpis.nazwa, komentarz.as_deref(), wpis.data, czas)
                        }) {
                            schowaj(zamyka, move || otwarty_wpis.set(None));
                        }
                    }},
                    on_kategoria: {
                        let id = zapisany.id.clone();
                        move |kategoria: String| {
                            let id = id.clone();
                            let mut do_cofniecia = None;
                            if wykonaj(budzet, folder, komunikaty, |budzet, czas| {
                                let (zmiany, zmienione) =
                                    budzet.zmien_kategorie_z_cofnieciem(&id, &kategoria, czas);
                                do_cofniecia = zmienione;
                                zmiany
                            }) && let Some(zmienione) =
                                do_cofniecia.filter(|zmienione| zmienione.objela_inne_wpisy())
                            {
                                // Pasek „Zmieniono N wpisów · Cofnij” pokaże się po zamknięciu panelu wpisu.
                                wczytany.set(None);
                                blad_pliku.set(None);
                                usuniety.set(Some(DoCofniecia::ZmianaKategorii(zmienione)));
                            }
                        }
                    },
                    on_usun: {
                        let id = zapisany.id.clone();
                        move |_| {
                            let id = id.clone();
                            let mut usuniety_wpis = None;
                            if wykonaj(budzet, folder, komunikaty, |budzet, czas| {
                                let (zmiany, wpis) = budzet.usun_wpis(&id, czas).unzip();
                                usuniety_wpis = wpis;
                                zmiany.unwrap_or_default()
                            }) {
                                wczytany.set(None);
                                blad_pliku.set(None);
                                usuniety.set(usuniety_wpis.map(|wpis| DoCofniecia::Usuniete(vec![wpis])));
                                otwarty_wpis.set(None);
                            }
                        }
                    },
                    on_zamknij: move |_| schowaj(zamyka, move || otwarty_wpis.set(None)),
                }
            }
            if kategoria_zaznaczonych() && zaznaczanie {
                div { class: klasa("zaslona", zamyka()), onclick: move |_| schowaj(zamyka, move || kategoria_zaznaczonych.set(false)) }
                PanelKategoriiZaznaczonych {
                    zamyka: zamyka(),
                    liczba: zaznaczone_teraz.len(),
                    on_wybierz: {
                        let ids = zaznaczone_teraz.clone();
                        move |kategoria: String| {
                            let ids = ids.clone();
                            if wykonaj(budzet, folder, komunikaty, move |budzet, czas| {
                                budzet.zmien_kategorie_wpisow(&ids, &kategoria, czas)
                            }) {
                                zaznaczone.write().clear();
                                schowaj(zamyka, move || kategoria_zaznaczonych.set(false));
                            }
                        }
                    },
                    on_zamknij: move |_| schowaj(zamyka, move || kategoria_zaznaczonych.set(false)),
                }
            }
            if przeglad_dubli() {
                div { class: klasa("zaslona", zamyka()), onclick: move |_| schowaj(zamyka, move || przeglad_dubli.set(false)) }
                PanelDubli {
                    zamyka: zamyka(),
                    para: para_dubli,
                    numer: przejrzane_duble + 1,
                    razem: przejrzane_duble + duble.read().len(),
                    mozna_cofnac: przejrzane_duble > 0,
                    dzisiaj,
                    on_ten_sam: {
                        let para = biezacy_dubel.clone();
                        move |_| if let Some(para) = para.clone() { zdecyduj(para, true) }
                    },
                    on_rozne: {
                        let para = biezacy_dubel.clone();
                        move |_| if let Some(para) = para.clone() { zdecyduj(para, false) }
                    },
                    on_cofnij: move |_| cofnij_dubel(),
                    on_zamknij: move |_| schowaj(zamyka, move || przeglad_dubli.set(false)),
                }
            }
            if let Some(zapisany) = szczegoly().and_then(|id| zapisany_po_id(&id)) {
                // Otwarte z panelu dnia zastępują go do zamknięcia – dla „Wstecz” to dwie warstwy.
                div {
                    class: klasa("zaslona", zamyka()),
                    "data-warstwy": if otwarty_dzien.read().is_some() { "2" } else { "1" },
                    onclick: move |_| schowaj(zamyka, move || szczegoly.set(None)),
                }
                PanelSzczegolow {
                    zamyka: zamyka(),
                    zapisany,
                    dzisiaj,
                    on_zamknij: move |_| schowaj(zamyka, move || szczegoly.set(None)),
                }
            } else if let Some(data) = otwarty_dzien() {
                div { class: klasa("zaslona", zamyka()), onclick: move |_| schowaj(zamyka, move || otwarty_dzien.set(None)) }
                PanelDnia {
                    zamyka: zamyka(),
                    data,
                    dzisiaj,
                    wpisy,
                    on_zamknij: move |_| schowaj(zamyka, move || otwarty_dzien.set(None)),
                    on_wpis: pokaz_szczegoly,
                }
            }
            if let Some(okno) = okno_kategorii() {
                div { class: klasa("zaslona", zamyka_kategorie()), onclick: move |_| schowaj(zamyka_kategorie, move || okno_kategorii.set(None)) }
                match okno {
                    OknoKategorii::Nowa => rsx! {
                        PanelKategorii {
                            zamyka: zamyka_kategorie(),
                            opis: None,
                            on_zapisz: move |nowy: NowyOpis| {
                                if let Some(id) = dodaj_kategorie(nowy) {
                                    nowa_kategoria.set(Some(id));
                                    schowaj(zamyka_kategorie, move || okno_kategorii.set(None));
                                }
                            },
                            on_zamknij: move |_| schowaj(zamyka_kategorie, move || okno_kategorii.set(None)),
                        }
                    },
                    OknoKategorii::Lista(nad) => rsx! {
                        PanelListyKategorii {
                            zamyka: zamyka_kategorie(),
                            on_otworz: move |id: String| okno_kategorii.set(Some(OknoKategorii::Lista(Some(NadLista::Jedna(id))))),
                            on_nowa: move |_| okno_kategorii.set(Some(OknoKategorii::Lista(Some(NadLista::Nowa)))),
                            on_kolejnosc: move |ids: Vec<String>| {
                                wykonaj(budzet, folder, komunikaty, move |budzet, czas| budzet.ustaw_kolejnosc_kategorii(ids, czas));
                            },
                            on_zamknij: move |_| schowaj(zamyka_kategorie, move || okno_kategorii.set(None)),
                        }
                        if let Some(nad) = nad {
                            div {
                                class: klasa("zaslona", zamyka_kategorie() || zamyka_nad_lista()),
                                onclick: move |_| schowaj(zamyka_nad_lista, move || okno_kategorii.set(Some(OknoKategorii::Lista(None)))),
                            }
                            match nad {
                                NadLista::Nowa => rsx! {
                                    PanelKategorii {
                                        zamyka: zamyka_kategorie() || zamyka_nad_lista(),
                                        opis: None,
                                        on_zapisz: move |nowy: NowyOpis| {
                                            if dodaj_kategorie(nowy).is_some() {
                                                schowaj(zamyka_nad_lista, move || okno_kategorii.set(Some(OknoKategorii::Lista(None))));
                                            }
                                        },
                                        on_zamknij: move |_| schowaj(zamyka_nad_lista, move || okno_kategorii.set(Some(OknoKategorii::Lista(None)))),
                                    }
                                },
                                NadLista::Jedna(id) => rsx! {
                                    PanelKategorii {
                                        key: "{id}",
                                        zamyka: zamyka_kategorie() || zamyka_nad_lista(),
                                        opis: Some(zestaw_kategorii.read().opis(&id)),
                                        liczba_wpisow: budzet.read().liczba_wpisow_kategorii(&id),
                                        on_zapisz: {
                                            let id = id.clone();
                                            move |nowy: NowyOpis| {
                                                let id = id.clone();
                                                if wykonaj(budzet, folder, komunikaty, move |budzet, czas| {
                                                    budzet
                                                        .opisz_kategorie(&id, &nowy.nazwa, &nowy.ikona, &nowy.kolor, czas)
                                                        .unwrap_or_default()
                                                }) {
                                                    schowaj(zamyka_nad_lista, move || okno_kategorii.set(Some(OknoKategorii::Lista(None))));
                                                }
                                            }
                                        },
                                        on_usun: {
                                            let id = id.clone();
                                            move |cel: String| {
                                                let id = id.clone();
                                                let mut usunieta = None;
                                                if wykonaj(budzet, folder, komunikaty, |budzet, czas| {
                                                    let (zmiany, opis) = budzet.usun_kategorie(&id, &cel, czas).unzip();
                                                    usunieta = opis;
                                                    zmiany.unwrap_or_default()
                                                }) && let Some(opis) = usunieta
                                                {
                                                    wczytany.set(None);
                                                    blad_pliku.set(None);
                                                    usuniety.set(Some(DoCofniecia::Kategoria(opis)));
                                                    schowaj(zamyka_kategorie, move || okno_kategorii.set(None));
                                                }
                                            }
                                        },
                                        on_zamknij: move |_| schowaj(zamyka_nad_lista, move || okno_kategorii.set(Some(OknoKategorii::Lista(None)))),
                                    }
                                },
                            }
                        }
                    },
                }
            }
        }
    }
}

#[component]
fn WierszWpisu(
    id: String,
    wpis: Wpis,
    komentarz: Option<String>,
    zaznaczony: bool,
    /// Tryb zaznaczania: dotknięcie zaznacza albo odznacza zamiast otwierać.
    zaznaczanie: bool,
    on_otworz: EventHandler<()>,
    on_zaznacz: EventHandler<()>,
) -> Element {
    let klasa_kwoty = if wpis.kwota_zl > 0 {
        "kwota wplyw"
    } else {
        "kwota"
    };
    rsx! {
        div {
            class: if zaznaczony { "wpis zaznaczony" } else { "wpis" },
            "data-id": "{id}",
            onclick: move |_| match zaznaczanie {
                true => on_zaznacz.call(()),
                false => on_otworz.call(()),
            },
            // Kratka: zawsze na komputerze, na telefonie tylko w trybie zaznaczania.
            button {
                class: "kratka",
                role: "checkbox",
                "aria-checked": "{zaznaczony}",
                "aria-label": "Zaznacz {wpis.nazwa}",
                onclick: move |zdarzenie| {
                    zdarzenie.stop_propagation();
                    on_zaznacz.call(());
                },
                if zaznaczony { "✓" }
            }
            div { class: "opis",
                div { class: "nazwa", "{wpis.nazwa}" }
                div { class: "wpis-dol",
                    // Sama etykieta: kategorię zmienia się w panelu wpisu.
                    Pastylka { kategoria: wpis.kategoria.clone() }
                    if let Some(komentarz) = komentarz {
                        span { class: "wpis-komentarz", "{komentarz}" }
                    }
                }
            }
            div { class: klasa_kwoty, {zapis_kwoty_wiersza(wpis.kwota_zl)} }
        }
    }
}

/// Dotknięty wpis: ta sama linijka co w panelu „+” („kwota, nazwa, komentarz”, opcjonalnie data),
/// wypełniona wpisem; Enter albo „Zapisz” zapisuje. Pod spodem pełny opis z banku.
#[component]
fn PanelOtwartegoWpisu(
    /// Panel właśnie się chowa (animacja).
    zamyka: bool,
    zapisany: ZapisanyWpis,
    dzisiaj: Data,
    on_zapisz: EventHandler<Linia>,
    /// Kategoria wybrana z pastylki – zapisuje się od razu, panel zostaje otwarty.
    on_kategoria: EventHandler<String>,
    /// Usuwa od razu, bez pytania – pasek na dole daje „Cofnij”.
    on_usun: EventHandler<()>,
    on_zamknij: EventHandler<()>,
) -> Element {
    let z_wyciagu = zapisany.wyciag.is_some();
    let notatka = zapisany.notatka.clone();
    let mut tekst = use_signal(|| {
        linijka_wpisu(
            &zapisany.wpis,
            notatka
                .as_deref()
                .and_then(|notatka| komentarz_z_notatki(notatka, z_wyciagu)),
        )
    });
    let mut wybor_otwarty = use_signal(|| false);
    let mut pole = use_fokus_po_oknie_kategorii();
    let data_wpisu = zapisany.wpis.data;
    let rozbierz = move || rozbierz_linie(&tekst.read(), data_wpisu, &PamiecKategorii::default());
    let wynik = rozbierz();
    let surowa = zapisany
        .wyciag
        .as_ref()
        .and(zapisany.notatka.as_deref())
        .map(surowa_nazwa);
    let opis_banku = zapisany
        .notatka
        .as_deref()
        .filter(|_| z_wyciagu)
        .map(opis_z_banku);
    let wskazowka = match surowa {
        Some(surowa) => format!(
            "Kategoria trafi do wszystkich wpisów z banku „{}”, nazwa – do wpisów „{surowa}”, także wcześniejszych; kwota, data i komentarz – tylko do tego.",
            Some(uprosc_nazwe(surowa))
                .filter(|uproszczona| !uproszczona.is_empty())
                .unwrap_or_else(|| surowa.to_string())
        ),
        None => "Kwota, nazwa, komentarz – jak przy nowym wpisie.".to_string(),
    };
    let zapisz = move || {
        if let Ok(linia) = rozbierz() {
            on_zapisz.call(linia);
        }
    };
    rsx! {
        div { class: klasa("panel", zamyka), role: "dialog", "aria-label": "Wpis",
            div { class: "uchwyt" }
            input {
                class: "pole",
                "aria-label": "Wpis: kwota, nazwa, komentarz",
                autocomplete: "off",
                "enterkeyhint": "done",
                value: "{tekst}",
                onmounted: move |zdarzenie| async move {
                    let _ = zdarzenie.set_focus(true).await;
                    pole.set(Some(zdarzenie.data()));
                },
                oninput: move |zdarzenie| tekst.set(zdarzenie.value()),
                onkeydown: move |zdarzenie| match zdarzenie.key() {
                    Key::Enter => zapisz(),
                    Key::Escape => on_zamknij.call(()),
                    _ => {}
                },
            }
            div { class: "podglad",
                match &wynik {
                    Ok(Linia { wpis, komentarz }) => rsx! {
                        span { class: if wpis.kwota_zl > 0 { "kw wplyw" } else { "kw" }, {zapis_kwoty(wpis.kwota_zl)} }
                        Pastylka {
                            kategoria: zapisany.wpis.kategoria.clone(),
                            on_dotknij: move |_| wybor_otwarty.toggle(),
                        }
                        span { class: "chip", {etykieta_dnia(wpis.data, dzisiaj)} }
                        if let Some(komentarz) = komentarz {
                            span { class: "komentarz", "{komentarz}" }
                        }
                    },
                    Err(blad) => rsx! {
                        span { class: "blad", {blad.komunikat()} }
                    },
                }
            }
            if wybor_otwarty() {
                WyborKategorii {
                    on_wybierz: move |kategoria: String| {
                        wybor_otwarty.set(false);
                        on_kategoria.call(kategoria);
                    },
                }
            }
            if let Some(opis) = opis_banku {
                p { class: "notatka", "Z banku: {opis}" }
            }
            div { class: "wskazowka", "{wskazowka}" }
            div { class: "przyciski-wpisu",
                button {
                    class: "usun-wpis",
                    onmousedown: |zdarzenie| zdarzenie.prevent_default(),
                    onclick: move |_| on_usun.call(()),
                    "Usuń"
                }
                button {
                    class: "zapisz-wpis",
                    disabled: wynik.is_err(),
                    onmousedown: |zdarzenie| zdarzenie.prevent_default(),
                    onclick: move |_| zapisz(),
                    "Zapisz"
                }
            }
        }
    }
}

#[component]
fn PanelWpisu(
    /// Panel właśnie się chowa (animacja).
    zamyka: bool,
    dzisiaj: Data,
    pamiec: ReadSignal<PamiecKategorii>,
    /// Wpis z komentarzem i czy zapamiętać jego kategorię (wybraną ręcznie) dla nazwy.
    on_zapisz: EventHandler<(Linia, bool)>,
    on_zamknij: EventHandler<()>,
    /// Odczytany wyciąg z banku i nazwa jego pliku.
    on_wyciag: EventHandler<(String, OdczytanyWyciag)>,
) -> Element {
    let mut tekst = use_signal(String::new);
    let mut wybor_otwarty = use_signal(|| false);
    let mut pole = use_fokus_po_oknie_kategorii();
    // Kategoria wybrana ręcznie dla danej nazwy; po zmianie nazwy znów zgadujemy.
    let mut wybrana = use_signal(|| None::<(String, String)>);
    let wpis_z_kategoria = move || -> Result<Linia, BladWpisu> {
        let mut linia = rozbierz_linie(&tekst.read(), dzisiaj, &pamiec.read())?;
        if let Some((nazwa, kategoria)) = wybrana.read().as_ref()
            && *nazwa == linia.wpis.nazwa
        {
            linia.wpis.kategoria = kategoria.clone();
        }
        Ok(linia)
    };
    let wynik = wpis_z_kategoria();
    let zapisz = move || {
        if let Ok(linia) = wpis_z_kategoria() {
            let wybrana_dla_nazwy = wybrana
                .read()
                .as_ref()
                .is_some_and(|(nazwa, _)| *nazwa == linia.wpis.nazwa);
            on_zapisz.call((linia, wybrana_dla_nazwy));
        }
    };

    rsx! {
        div { class: klasa("panel panel-nowy", zamyka),
            div { class: "uchwyt" }
            input {
                class: "pole",
                placeholder: "np. 39, sklep, zakupy na weekend",
                autocomplete: "off",
                "enterkeyhint": "done",
                value: "{tekst}",
                onmounted: move |zdarzenie| async move {
                    let _ = zdarzenie.set_focus(true).await;
                    pole.set(Some(zdarzenie.data()));
                },
                oninput: move |zdarzenie| tekst.set(zdarzenie.value()),
                onkeydown: move |zdarzenie| match zdarzenie.key() {
                    Key::Enter => zapisz(),
                    Key::Escape => on_zamknij.call(()),
                    _ => {}
                },
            }
            div { class: "podglad",
                match &wynik {
                    Ok(Linia { wpis, komentarz }) => rsx! {
                        span { class: if wpis.kwota_zl > 0 { "kw wplyw" } else { "kw" }, {zapis_kwoty(wpis.kwota_zl)} }
                        Pastylka {
                            kategoria: wpis.kategoria.clone(),
                            on_dotknij: move |_| wybor_otwarty.toggle(),
                        }
                        span { class: "chip", {etykieta_dnia(wpis.data, dzisiaj)} }
                        if let Some(komentarz) = komentarz {
                            span { class: "komentarz", "{komentarz}" }
                        }
                    },
                    Err(blad) if !tekst.read().trim().is_empty() => rsx! {
                        span { class: "blad", {blad.komunikat()} }
                    },
                    Err(_) => rsx! {},
                }
            }
            if wybor_otwarty() {
                if let Ok(linia) = &wynik {
                    WyborKategorii {
                        on_wybierz: {
                            let nazwa = linia.wpis.nazwa.clone();
                            move |kategoria: String| {
                                wybrana.set(Some((nazwa.clone(), kategoria.to_string())));
                                wybor_otwarty.set(false);
                            }
                        },
                    }
                }
            }
            // Jak w panelu otwartego wpisu: przycisk nie zabiera fokusu polu (klawiatura zostaje).
            button {
                class: "zapisz-wpis",
                disabled: wynik.is_err(),
                onmousedown: |zdarzenie| zdarzenie.prevent_default(),
                onclick: move |_| zapisz(),
                "Zapisz"
            }
            WczytajWyciag { on_wyciag }
        }
    }
}

/// Linux: okno wyboru pliku CSV z banku.
#[cfg(not(target_os = "android"))]
#[component]
fn WczytajWyciag(on_wyciag: EventHandler<(String, OdczytanyWyciag)>) -> Element {
    let mut blad = use_signal(|| None::<String>);
    rsx! {
        label { class: "przycisk-wyciagu",
            "Wczytaj wyciąg z banku"
            input {
                r#type: "file",
                accept: ".csv,text/csv",
                onchange: move |zdarzenie| {
                    let Some(sciezka) = zdarzenie.files().first().map(|plik| plik.path()) else {
                        return;
                    };
                    let plik = sciezka
                        .file_name()
                        .map(|nazwa| nazwa.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    match std::fs::read(&sciezka) {
                        Err(_) => blad.set(Some(format!("Nie da się otworzyć pliku {plik}."))),
                        Ok(bajty) => match budzet::wyciag::odczytaj_wyciag(&bajty) {
                            Ok(wyciag) => {
                                blad.set(None);
                                on_wyciag.call((plik, wyciag));
                            }
                            Err(powod) => blad.set(Some(komunikat_wyciagu(&powod))),
                        },
                    }
                },
            }
        }
        if let Some(tresc) = blad() {
            p { class: "blad", role: "alert", "{tresc}" }
        }
    }
}

/// Android: systemowe okno wyboru pliku; wynik przychodzi po powrocie do aplikacji
/// (jak przy wyborze folderu). Plik czytany na miejscu, bez kopii.
#[cfg(target_os = "android")]
#[component]
fn WczytajWyciag(on_wyciag: EventHandler<(String, OdczytanyWyciag)>) -> Element {
    use crate::android::PlikZAndroida;
    let mut blad = use_signal(|| None::<String>);
    use_hook(move || {
        let mut powroty = document::eval(
            r#"
            const wyslij = () => {
                dioxus.send(true);
                setTimeout(() => dioxus.send(true), 500);
            };
            document.addEventListener('visibilitychange', () => {
                if (document.visibilityState === 'visible') wyslij();
            });
            window.addEventListener('focus', wyslij);
            await new Promise(() => {});
            "#,
        );
        spawn(async move {
            while powroty.recv::<bool>().await.is_ok() {
                match crate::android::odbierz_wybrany_plik() {
                    None | Some(PlikZAndroida::Anulowany) => {}
                    Some(PlikZAndroida::Blad(powod)) => {
                        blad.set(Some(format!(
                            "Nie da się otworzyć wybranego pliku ({powod})."
                        )));
                    }
                    Some(PlikZAndroida::Plik { nazwa, bajty }) => {
                        match budzet::wyciag::odczytaj_wyciag(&bajty) {
                            Ok(wyciag) => {
                                blad.set(None);
                                on_wyciag.call((nazwa, wyciag));
                            }
                            Err(powod) => blad.set(Some(komunikat_wyciagu(&powod))),
                        }
                    }
                }
            }
        });
    });
    rsx! {
        button {
            class: "przycisk-wyciagu",
            onclick: move |_| crate::android::otworz_wybor_pliku(),
            "Wczytaj wyciąg z banku"
        }
        if let Some(tresc) = blad() {
            p { class: "blad", role: "alert", "{tresc}" }
        }
    }
}

fn komunikat_wyciagu(blad: &BladWyciagu) -> String {
    match blad {
        BladWyciagu::NieznanyFormat => {
            "To nie jest wyciąg CSV z ING („Lista transakcji”) ani z Revoluta.".to_string()
        }
        BladWyciagu::BlednyWiersz { numer } => {
            format!("Nie da się odczytać wiersza {numer} wyciągu – nic nie wczytano.")
        }
        BladWyciagu::Pusty => "W wyciągu nie ma żadnych transakcji.".to_string(),
    }
}

fn tekst_wczytania(wynik: &WynikWczytania) -> String {
    let bank = wynik.bank.nazwa_dopelniacz();
    match wynik.dodane {
        0 => format!("Z wyciągu {bank} nic nowego"),
        n => format!(
            "Wczytano {n} {} z {bank}",
            odmiana(n, "transakcję", "transakcje", "transakcji")
        ),
    }
}

/// „Pominięto: 5 w toku, 8 przelewów własnych · 3 już były”, albo nic, gdy nie ma czego pokazać.
fn tekst_pominietych(wynik: &WynikWczytania) -> Option<String> {
    let mut pominiete = Vec::new();
    if wynik.w_toku > 0 {
        pominiete.push(format!("{} w toku", wynik.w_toku));
    }
    if wynik.wlasne_przelewy > 0 {
        let n = wynik.wlasne_przelewy;
        pominiete.push(format!(
            "{n} {}",
            odmiana(n, "przelew własny", "przelewy własne", "przelewów własnych")
        ));
    }
    if wynik.inna_waluta > 0 {
        pominiete.push(format!("{} w innej walucie", wynik.inna_waluta));
    }
    if wynik.za_zero_zl > 0 {
        pominiete.push(format!("{} za 0 zł", wynik.za_zero_zl));
    }
    let mut czesci = Vec::new();
    if !pominiete.is_empty() {
        czesci.push(format!("Pominięto: {}", pominiete.join(", ")));
    }
    if wynik.juz_byly > 0 {
        let n = wynik.juz_byly;
        czesci.push(format!("{n} już {}", odmiana(n, "była", "były", "było")));
    }
    (!czesci.is_empty()).then(|| czesci.join(" · "))
}

/// Polska odmiana po liczbie: 1 transakcję, 2–4 transakcje, 5 transakcji (12–14 też „5”).
pub(crate) fn odmiana(
    n: usize,
    jeden: &'static str,
    kilka: &'static str,
    wiele: &'static str,
) -> &'static str {
    let dziesiatki = n % 100;
    match (n, n % 10) {
        (1, _) => jeden,
        (_, 2..=4) if !(12..=14).contains(&dziesiatki) => kilka,
        _ => wiele,
    }
}

/// Wpisy z innych urządzeń, które przyniósł Syncthing: folder czytany od nowa co 5 s
/// i przy każdym powrocie do aplikacji; ekran zmienia się tylko, gdy coś doszło.
/// Przy tym samym sygnale sprawdzana jest data: aplikacja wisząca w tle przez noc
/// dostaje nowy dzień (kopia dnia, „Dziś”, tempo limitów).
fn use_odswiezanie(
    folder: Signal<Rc<dyn Folder>>,
    mut budzet: Signal<Budzet>,
    mut komunikaty: Signal<Vec<String>>,
    wczytany: Signal<Option<WynikWczytania>>,
    mut dzis: Signal<Data>,
    mut miesiac: Signal<Data>,
) {
    use_hook(move || {
        let mut sygnaly = document::eval(
            r#"
            setInterval(() => dioxus.send(true), 5000);
            document.addEventListener('visibilitychange', () => {
                if (document.visibilityState === 'visible') dioxus.send(true);
            });
            window.addEventListener('focus', () => dioxus.send(true));
            await new Promise(() => {});
            "#,
        );
        spawn(async move {
            // Pliki z „Wyciągi” zgłoszone jako błędne albo nieprzeniesione: w tej sesji już ich
            // nie czytamy, żeby nie powtarzać komunikatu ani nie dopisywać wyciągu co 5 s.
            let mut pominiete = HashSet::new();
            wczytaj_folder_wyciagow(budzet, folder, komunikaty, wczytany, &mut pominiete);
            while sygnaly.recv::<bool>().await.is_ok() {
                let nowy_dzien = czas_lokalny::dzisiaj();
                let poprzedni_dzien = *dzis.peek();
                if nowy_dzien != poprzedni_dzien {
                    let mut nowy = budzet.peek().clone();
                    let bez_limitow = nowy.czy_bez_limitow();
                    let problemy = przygotuj_dzien(&**folder.peek(), &mut nowy, nowy_dzien);
                    if bez_limitow && !nowy.czy_bez_limitow() {
                        budzet.set(nowy);
                    }
                    for problem in problemy {
                        if !komunikaty.peek().contains(&problem) {
                            komunikaty.write().push(problem);
                        }
                    }
                    let ogladany = *miesiac.peek();
                    let po_zmianie = miesiac_po_zmianie_dnia(ogladany, poprzedni_dzien, nowy_dzien);
                    if po_zmianie != ogladany {
                        miesiac.set(po_zmianie);
                    }
                    dzis.set(nowy_dzien);
                }
                // Niedostępny folder pokazuje pasek przy pierwszej próbie zapisu; tu bez komunikatu.
                let Ok(z_folderu) = wczytaj_folder(&**folder.peek()) else {
                    continue;
                };
                let mut nowy = budzet.peek().clone();
                if nowy.odswiez(z_folderu.pliki) {
                    budzet.set(nowy);
                }
                wczytaj_folder_wyciagow(budzet, folder, komunikaty, wczytany, &mut pominiete);
            }
        });
    });
}

/// Linux nie ma „Udostępnij”; pliki z banku przychodzą przyciskiem albo przez „Wyciągi”.
#[cfg(not(target_os = "android"))]
fn use_udostepnione(
    _folder: Signal<Rc<dyn Folder>>,
    _budzet: Signal<Budzet>,
    _komunikaty: Signal<Vec<String>>,
    _wczytany: Signal<Option<WynikWczytania>>,
    _blad_pliku: Signal<Option<String>>,
    _miesiac: Signal<Data>,
) {
}

/// „Udostępnij → Budżet”: plik czeka w module Androida, aż ekran główny go odbierze –
/// przy otwarciu (także po wyborze folderu) i przy każdym powrocie do aplikacji.
#[cfg(target_os = "android")]
fn use_udostepnione(
    folder: Signal<Rc<dyn Folder>>,
    budzet: Signal<Budzet>,
    komunikaty: Signal<Vec<String>>,
    wczytany: Signal<Option<WynikWczytania>>,
    blad_pliku: Signal<Option<String>>,
    miesiac: Signal<Data>,
) {
    use_hook(move || {
        let mut powroty = document::eval(
            r#"
            const wyslij = () => {
                dioxus.send(true);
                setTimeout(() => dioxus.send(true), 500);
            };
            document.addEventListener('visibilitychange', () => {
                if (document.visibilityState === 'visible') wyslij();
            });
            window.addEventListener('focus', wyslij);
            wyslij();
            await new Promise(() => {});
            "#,
        );
        spawn(async move {
            while powroty.recv::<bool>().await.is_ok() {
                if let Some(plik) = crate::android::odbierz_udostepniony() {
                    przyjmij_udostepniony(
                        plik, folder, budzet, komunikaty, wczytany, blad_pliku, miesiac,
                    );
                }
            }
        });
    });
}

/// Wyciąg trafia do „Wyciągi”, wczytuje się od razu (widok na miesiąc końca wyciągu)
/// i odkłada do „Wyciągi/Wczytane”; plik, który nie jest wyciągiem, do folderu nie trafia.
#[cfg(target_os = "android")]
fn przyjmij_udostepniony(
    plik: crate::android::PlikZAndroida,
    folder: Signal<Rc<dyn Folder>>,
    budzet: Signal<Budzet>,
    mut komunikaty: Signal<Vec<String>>,
    mut wczytany: Signal<Option<WynikWczytania>>,
    mut blad_pliku: Signal<Option<String>>,
    mut miesiac: Signal<Data>,
) {
    use crate::android::PlikZAndroida;
    let (nazwa, bajty) = match plik {
        PlikZAndroida::Anulowany => return,
        PlikZAndroida::Blad(powod) => {
            wczytany.set(None);
            blad_pliku.set(Some(format!(
                "Nie da się otworzyć udostępnionego pliku ({powod})."
            )));
            return;
        }
        PlikZAndroida::Plik { nazwa, bajty } => (nazwa, bajty),
    };
    let wyciag = match budzet::wyciag::odczytaj_wyciag(&bajty) {
        Ok(wyciag) => wyciag,
        Err(powod) => {
            wczytany.set(None);
            blad_pliku.set(Some(komunikat_wyciagu(&powod)));
            return;
        }
    };
    // Bez kopii w „Wyciągi” wyciąg i tak się wczytuje; kopia to tylko porządek w folderze.
    let w_folderze =
        match budzet::folder_wyciagow::zapisz_do_wyciagow(&**folder.peek(), &nazwa, &bajty) {
            Ok(zapisana) => Some(zapisana),
            Err(_) => {
                komunikaty.write().push(format!(
                    "Nie udało się zapisać „{nazwa}” w folderze Wyciągi."
                ));
                None
            }
        };
    let plik = w_folderze.clone().unwrap_or(nazwa);
    let mut wynik = None;
    let zapisany = wykonaj(budzet, folder, komunikaty, |budzet, czas| {
        let (zmiany, podsumowanie) = budzet.wczytaj_wyciag(&wyciag, &plik, czas);
        wynik = Some(podsumowanie);
        zmiany
    });
    if !zapisany {
        // Plik został w „Wyciągi”: wczyta się sam, gdy folder wróci.
        return;
    }
    if let Some(zapisana) = w_folderze
        && odloz_wczytany(&**folder.peek(), &zapisana).is_err()
    {
        komunikaty.write().push(format!(
            "Wczytano „{zapisana}”, ale nie udało się go przenieść do Wyciągi/Wczytane."
        ));
    }
    blad_pliku.set(None);
    miesiac.set(wyciag.do_.przesun_miesiac(0));
    wczytany.set(wynik);
}

/// Wczytuje nowe pliki z „Wyciągi” i odkłada je do „Wyciągi/Wczytane”. Pasek pokazuje
/// ostatni wyciąg, z którego coś doszło; błędne pliki – komunikat raz na sesję.
fn wczytaj_folder_wyciagow(
    budzet: Signal<Budzet>,
    folder: Signal<Rc<dyn Folder>>,
    mut komunikaty: Signal<Vec<String>>,
    mut wczytany: Signal<Option<WynikWczytania>>,
    pominiete: &mut HashSet<String>,
) {
    let Ok(pliki) = nowe_pliki(&**folder.peek()) else {
        return;
    };
    for bledny in pliki.bledne {
        if pominiete.insert(bledny.plik.clone()) {
            komunikaty.write().push(format!(
                "Plik „{}” w folderze Wyciągi: {}",
                bledny.plik,
                komunikat_wyciagu(&bledny.blad)
            ));
        }
    }
    for nowy in pliki.wyciagi {
        if pominiete.contains(&nowy.plik) {
            continue;
        }
        let mut wynik = None;
        let zapisany = wykonaj(budzet, folder, komunikaty, |budzet, czas| {
            let (zmiany, podsumowanie) = budzet.wczytaj_wyciag(&nowy.wyciag, &nowy.plik, czas);
            wynik = Some(podsumowanie);
            zmiany
        });
        if !zapisany {
            return;
        }
        if odloz_wczytany(&**folder.peek(), &nowy.plik).is_err() {
            pominiete.insert(nowy.plik.clone());
            komunikaty.write().push(format!(
                "Wczytano „{}”, ale nie udało się go przenieść do Wyciągi/Wczytane.",
                nowy.plik
            ));
        }
        if let Some(wynik) = wynik
            && (wynik.dodane > 0 || wczytany.peek().is_none())
        {
            wczytany.set(Some(wynik));
        }
    }
}

/// Wczytuje folder, robi kopię dnia, a w budżecie bez limitów zapisuje domyślne
/// limity od bieżącego miesiąca. Problemy trafiają do `komunikaty`.
fn otworz_budzet(
    folder: &dyn Folder,
    urzadzenie: &str,
    dzisiaj: Data,
    mut komunikaty: Signal<Vec<String>>,
) -> Budzet {
    let mut nowe_komunikaty = Vec::new();
    // Przerwany zapis pliku tego urządzenia – przed odczytem i kopią dnia; błąd wyjdzie
    // przy pierwszym dopisaniu, które próbuje tego samego.
    let _ = dokoncz_zapis_urzadzenia(folder, urzadzenie);
    let pliki = match wczytaj_folder(folder) {
        Ok(wczytany) => {
            nowe_komunikaty.extend(wczytany.problemy.iter().map(|problem| problem.komunikat()));
            wczytany.pliki
        }
        Err(_) => {
            nowe_komunikaty.push(BRAK_FOLDERU.to_string());
            Vec::new()
        }
    };
    // Folder na pliki z banku; gdy się nie da, po prostu nic się z niego nie wczyta.
    let _ = przygotuj(folder);
    let mut budzet = Budzet::nowy(urzadzenie, pliki);
    nowe_komunikaty.extend(przygotuj_dzien(folder, &mut budzet, dzisiaj));
    komunikaty.set(nowe_komunikaty);
    budzet
}

/// To, co należy się każdemu nowemu dniu – przy otwarciu i gdy dzień zmieni się
/// przy otwartej aplikacji: kopia dnia, a w budżecie bez limitów domyślne limity
/// od bieżącego miesiąca. Zwraca komunikaty o problemach.
fn przygotuj_dzien(folder: &dyn Folder, budzet: &mut Budzet, dzisiaj: Data) -> Vec<String> {
    let mut problemy = Vec::new();
    if zrob_kopie_dnia(folder, dzisiaj).is_err() {
        problemy.push("Nie udało się zrobić dzisiejszej kopii zapasowej w „Kopie”.".to_string());
    }
    if budzet.czy_bez_limitow() {
        let domyslne = Limity::domyslne();
        let mut kopia = budzet.clone();
        let czas = teraz();
        let zmiany: Vec<Zmiana> = KATEGORIE
            .iter()
            .filter_map(|kategoria| Some((*kategoria, domyslne.kwota(kategoria)?)))
            .flat_map(|(kategoria, kwota)| {
                kopia.ustaw_limit(dzisiaj.rok, dzisiaj.miesiac, kategoria, kwota, czas)
            })
            .collect();
        if dopisz(folder, budzet.urzadzenie(), &zmiany).is_ok() {
            *budzet = kopia;
        }
    }
    problemy
}

/// Oglądany miesiąc po zmianie dnia: kto patrzył na bieżący miesiąc, przechodzi
/// na nowy bieżący; inny oglądany miesiąc zostaje.
fn miesiac_po_zmianie_dnia(ogladany: Data, poprzedni_dzien: Data, dzis: Data) -> Data {
    if ogladany == poprzedni_dzien.przesun_miesiac(0) {
        dzis.przesun_miesiac(0)
    } else {
        ogladany
    }
}

const BRAK_FOLDERU: &str =
    "Folder budżetu jest niedostępny – zmiany nie zapisują się. Sprawdź, czy folder istnieje.";

/// Wykonuje operację na kopii budżetu i dopisuje jej zmiany do pliku; budżet na ekranie
/// zmienia się dopiero po udanym zapisie. `false` = nie zapisano (komunikat na ekranie).
fn wykonaj(
    mut budzet: Signal<Budzet>,
    folder: Signal<Rc<dyn Folder>>,
    mut komunikaty: Signal<Vec<String>>,
    operacja: impl FnOnce(&mut Budzet, Czas) -> Vec<Zmiana>,
) -> bool {
    let mut nowy = budzet.peek().clone();
    let zmiany = operacja(&mut nowy, teraz());
    if zmiany.is_empty() {
        return true;
    }
    match dopisz(&**folder.peek(), nowy.urzadzenie(), &zmiany) {
        Ok(()) => {
            budzet.set(nowy);
            komunikaty.write().retain(|tresc| tresc != BRAK_FOLDERU);
            true
        }
        Err(_) => {
            if !komunikaty.peek().iter().any(|tresc| tresc == BRAK_FOLDERU) {
                komunikaty.write().push(BRAK_FOLDERU.to_string());
            }
            false
        }
    }
}

pub(crate) fn etykieta_dnia(data: Data, dzisiaj: Data) -> String {
    if data == dzisiaj {
        format!("dziś {:02}.{:02}", data.dzien, data.miesiac)
    } else {
        format!("{:02}.{:02}", data.dzien, data.miesiac)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use budzet::wyciag::Bank;

    fn wynik(
        dodane: usize,
        juz_byly: usize,
        w_toku: usize,
        inna_waluta: usize,
        wlasne: usize,
    ) -> WynikWczytania {
        WynikWczytania {
            id_wyciagu: "ing-x".to_string(),
            bank: Bank::Ing,
            dodane,
            juz_byly,
            w_toku,
            inna_waluta,
            wlasne_przelewy: wlasne,
            za_zero_zl: 0,
        }
    }

    #[test]
    fn nowy_miesiac_przenosi_tylko_widok_biezacego_miesiaca() {
        let wczoraj = Data::new(2026, 11, 30);
        let dzis = Data::new(2026, 12, 1);
        let listopad = Data::new(2026, 11, 1);
        let pazdziernik = Data::new(2026, 10, 1);
        assert_eq!(
            miesiac_po_zmianie_dnia(listopad, wczoraj, dzis),
            Data::new(2026, 12, 1)
        );
        assert_eq!(
            miesiac_po_zmianie_dnia(pazdziernik, wczoraj, dzis),
            pazdziernik
        );
        // Ten sam miesiąc: widok bez zmian.
        let grudzien = Data::new(2026, 12, 1);
        assert_eq!(
            miesiac_po_zmianie_dnia(grudzien, Data::new(2026, 12, 14), Data::new(2026, 12, 15)),
            grudzien
        );
        // Przełom roku.
        assert_eq!(
            miesiac_po_zmianie_dnia(grudzien, Data::new(2026, 12, 31), Data::new(2027, 1, 1)),
            Data::new(2027, 1, 1)
        );
    }

    #[test]
    fn odmiana_po_liczbie() {
        let t = |n| odmiana(n, "transakcję", "transakcje", "transakcji");
        assert_eq!(
            [t(1), t(2), t(4), t(5), t(12), t(14), t(22), t(25), t(0)],
            [
                "transakcję",
                "transakcje",
                "transakcje",
                "transakcji",
                "transakcji",
                "transakcji",
                "transakcje",
                "transakcji",
                "transakcji"
            ]
        );
    }

    #[test]
    fn tekst_paska_po_wczytaniu() {
        assert_eq!(
            tekst_wczytania(&wynik(224, 0, 5, 0, 8)),
            "Wczytano 224 transakcje z ING"
        );
        assert_eq!(
            tekst_wczytania(&wynik(1, 0, 0, 0, 0)),
            "Wczytano 1 transakcję z ING"
        );
        assert_eq!(
            tekst_wczytania(&wynik(0, 3, 0, 0, 0)),
            "Z wyciągu ING nic nowego"
        );
        assert_eq!(
            tekst_pominietych(&wynik(224, 0, 5, 0, 8)).as_deref(),
            Some("Pominięto: 5 w toku, 8 przelewów własnych")
        );
        assert_eq!(
            tekst_pominietych(&wynik(2, 1, 0, 2, 1)).as_deref(),
            Some("Pominięto: 1 przelew własny, 2 w innej walucie · 1 już była")
        );
        assert_eq!(
            tekst_pominietych(&wynik(2, 3, 0, 0, 0)).as_deref(),
            Some("3 już były")
        );
        assert_eq!(
            tekst_pominietych(&wynik(2, 5, 0, 0, 0)).as_deref(),
            Some("5 już było")
        );
        assert_eq!(tekst_pominietych(&wynik(3, 0, 0, 0, 0)), None);
        let za_zero = |n| WynikWczytania {
            za_zero_zl: n,
            ..wynik(1, 0, 0, 0, 0)
        };
        assert_eq!(
            tekst_pominietych(&za_zero(1)).as_deref(),
            Some("Pominięto: 1 za 0 zł")
        );
        assert_eq!(
            tekst_pominietych(&WynikWczytania {
                za_zero_zl: 3,
                ..wynik(1, 2, 5, 0, 0)
            })
            .as_deref(),
            Some("Pominięto: 5 w toku, 3 za 0 zł · 2 już były")
        );
    }

    #[test]
    fn tekst_paska_z_bankiem_w_dopelniaczu() {
        let revolut = |dodane, juz_byly| WynikWczytania {
            bank: Bank::Revolut,
            ..wynik(dodane, juz_byly, 0, 0, 0)
        };
        assert_eq!(
            tekst_wczytania(&revolut(3, 0)),
            "Wczytano 3 transakcje z Revoluta"
        );
        assert_eq!(
            tekst_wczytania(&revolut(0, 2)),
            "Z wyciągu Revoluta nic nowego"
        );
    }
}
