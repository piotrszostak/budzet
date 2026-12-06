//! Zestaw kategorii: gotowe i własne, z nazwą, ikoną i kolorem, usuwanie
//! z przeniesieniem wpisów i kolejność.
//!
//! Kategoria ma stały identyfikator: gotowa – swoją pierwotną nazwę („Jedzenie”),
//! własna – nazwę z chwili założenia. Wpisy, limity i poprawki trzymają identyfikator,
//! więc zmiana nazwy nie przepisuje wpisów.

use std::collections::{HashMap, HashSet};

use crate::kategorie::{BEZ_KATEGORII, KATEGORIE};

/// Najdłuższa nazwa kategorii (w znakach).
pub const NAJDLUZSZA_NAZWA: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpisKategorii {
    pub id: String,
    pub nazwa: String,
    /// Nazwa ikony Phosphor, np. „shopping-cart”.
    pub ikona: String,
    /// Nazwa koloru z palety aplikacji, np. „zielony”.
    pub kolor: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BladNazwy {
    Pusta,
    Zajeta,
    ZaDluga,
}

/// Kolory do wyboru, z `styl.css` (`--zielony-t` tło, `--zielony-x` tekst, `--zielony-p` pasek).
pub const KOLORY: [&str; 12] = [
    "zielony",
    "niebieski",
    "braz",
    "pomar",
    "fiolet",
    "roz",
    "zolty",
    "szary",
    "turkus",
    "czerwony",
    "granat",
    "oliwka",
];

/// Ikony do wyboru (Phosphor 2.1.1, licencja MIT w `ikony/LICENSE`): nazwa i SVG.
pub const IKONY: [(&str, &str); 40] = [
    ("shopping-cart", include_str!("ikony/shopping-cart.svg")),
    ("car", include_str!("ikony/car.svg")),
    ("house", include_str!("ikony/house.svg")),
    ("coffee", include_str!("ikony/coffee.svg")),
    ("ticket", include_str!("ikony/ticket.svg")),
    ("heartbeat", include_str!("ikony/heartbeat.svg")),
    ("money", include_str!("ikony/money.svg")),
    ("question", include_str!("ikony/question.svg")),
    ("fork-knife", include_str!("ikony/fork-knife.svg")),
    ("pizza", include_str!("ikony/pizza.svg")),
    ("t-shirt", include_str!("ikony/t-shirt.svg")),
    ("baby", include_str!("ikony/baby.svg")),
    ("paw-print", include_str!("ikony/paw-print.svg")),
    ("gift", include_str!("ikony/gift.svg")),
    ("barbell", include_str!("ikony/barbell.svg")),
    ("bicycle", include_str!("ikony/bicycle.svg")),
    ("bus", include_str!("ikony/bus.svg")),
    ("gas-pump", include_str!("ikony/gas-pump.svg")),
    ("airplane", include_str!("ikony/airplane.svg")),
    (
        "suitcase-rolling",
        include_str!("ikony/suitcase-rolling.svg"),
    ),
    ("book-open", include_str!("ikony/book-open.svg")),
    ("graduation-cap", include_str!("ikony/graduation-cap.svg")),
    ("pill", include_str!("ikony/pill.svg")),
    ("first-aid", include_str!("ikony/first-aid.svg")),
    ("device-mobile", include_str!("ikony/device-mobile.svg")),
    ("wifi-high", include_str!("ikony/wifi-high.svg")),
    ("lightning", include_str!("ikony/lightning.svg")),
    ("drop", include_str!("ikony/drop.svg")),
    ("wrench", include_str!("ikony/wrench.svg")),
    ("plant", include_str!("ikony/plant.svg")),
    ("scissors", include_str!("ikony/scissors.svg")),
    ("game-controller", include_str!("ikony/game-controller.svg")),
    ("film-slate", include_str!("ikony/film-slate.svg")),
    ("music-notes", include_str!("ikony/music-notes.svg")),
    ("piggy-bank", include_str!("ikony/piggy-bank.svg")),
    ("credit-card", include_str!("ikony/credit-card.svg")),
    ("receipt", include_str!("ikony/receipt.svg")),
    ("briefcase", include_str!("ikony/briefcase.svg")),
    ("hand-heart", include_str!("ikony/hand-heart.svg")),
    ("umbrella", include_str!("ikony/umbrella.svg")),
];

/// SVG ikony o tej nazwie; nieznana (np. z nowszej wersji) – znak zapytania.
pub fn ikona_svg(nazwa: &str) -> &'static str {
    IKONY
        .iter()
        .find(|(ikona, _)| *ikona == nazwa)
        .map(|(_, svg)| *svg)
        .unwrap_or(include_str!("ikony/question.svg"))
}

/// Ikona i kolor gotowych kategorii.
const WYGLAD_GOTOWYCH: [(&str, &str, &str); 8] = [
    ("Jedzenie", "shopping-cart", "zielony"),
    ("Transport", "car", "niebieski"),
    ("Dom", "house", "braz"),
    ("Kawiarnie", "coffee", "pomar"),
    ("Rozrywka", "ticket", "fiolet"),
    ("Zdrowie", "heartbeat", "roz"),
    ("Wypłata", "money", "zolty"),
    (BEZ_KATEGORII, "question", "szary"),
];

const IKONA_NIEZNANEJ: &str = "question";
const KOLOR_NIEZNANEJ: &str = "szary";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kategorie {
    /// Opisy zmienione albo dodane przez użytkownika (id → opis).
    opisy: HashMap<String, OpisKategorii>,
    /// Usunięte: id → kategoria, do której przeszły wpisy.
    usuniete: HashMap<String, String>,
    /// Własne kategorie w kolejności pierwszego opisu.
    wlasne: Vec<String>,
    /// Kolejność ustawiona przez użytkownika (bez „Bez kategorii”, zawsze ostatniej).
    kolejnosc: Vec<String>,
}

impl Kategorie {
    /// Nowy albo zmieniony opis; przywraca usuniętą kategorię.
    pub fn opisz(&mut self, opis: OpisKategorii) {
        if opis.id == BEZ_KATEGORII {
            return;
        }
        if !czy_gotowa(&opis.id) && !self.wlasne.contains(&opis.id) {
            self.wlasne.push(opis.id.clone());
        }
        self.usuniete.remove(&opis.id);
        self.opisy.insert(opis.id.clone(), opis);
    }

    /// Usunięcie; wpisy kategorii przechodzą do `cel`.
    pub fn usun(&mut self, id: &str, cel: &str) {
        if id == BEZ_KATEGORII {
            return;
        }
        self.usuniete.insert(id.to_string(), cel.to_string());
    }

    pub fn ustaw_kolejnosc(&mut self, ids: Vec<String>) {
        self.kolejnosc = ids;
    }

    /// Kategorie do wyboru: najpierw w ustawionej kolejności, potem pozostałe gotowe,
    /// potem własne w kolejności założenia; „Bez kategorii” zawsze na końcu.
    pub fn lista(&self) -> Vec<OpisKategorii> {
        let mut ids: Vec<&str> = Vec::new();
        let kandydaci = self
            .kolejnosc
            .iter()
            .map(String::as_str)
            .chain(KATEGORIE.iter().copied())
            .chain(self.wlasne.iter().map(String::as_str));
        for id in kandydaci {
            let istnieje = czy_gotowa(id) || self.wlasne.iter().any(|wlasna| wlasna == id);
            if istnieje
                && id != BEZ_KATEGORII
                && !self.usuniete.contains_key(id)
                && !ids.contains(&id)
            {
                ids.push(id);
            }
        }
        ids.push(BEZ_KATEGORII);
        ids.into_iter().map(|id| self.opis(id)).collect()
    }

    /// Opis kategorii; nieznana (np. z nowszej wersji) ma nazwę równą id i szary znak zapytania.
    pub fn opis(&self, id: &str) -> OpisKategorii {
        if let Some(opis) = self.opisy.get(id) {
            return opis.clone();
        }
        let (ikona, kolor) = WYGLAD_GOTOWYCH
            .iter()
            .find(|(gotowa, _, _)| *gotowa == id)
            .map(|(_, ikona, kolor)| (*ikona, *kolor))
            .unwrap_or((IKONA_NIEZNANEJ, KOLOR_NIEZNANEJ));
        OpisKategorii {
            id: id.to_string(),
            nazwa: id.to_string(),
            ikona: ikona.to_string(),
            kolor: kolor.to_string(),
        }
    }

    /// Kategoria, w której wpis tej kategorii jest teraz: po usunięciach (także kolejnych)
    /// ta, do której przeniesiono wpisy; przy zapętleniu – „Bez kategorii”.
    pub fn docelowa(&self, id: &str) -> String {
        let mut obecna = id;
        let mut odwiedzone: HashSet<&str> = HashSet::new();
        while let Some(cel) = self.usuniete.get(obecna) {
            if !odwiedzone.insert(obecna) {
                return BEZ_KATEGORII.to_string();
            }
            obecna = cel;
        }
        obecna.to_string()
    }

    pub fn czy_usunieta(&self, id: &str) -> bool {
        self.usuniete.contains_key(id)
    }

    /// Przycięta nazwa, jeśli da się jej użyć; `poza` – kategoria, której nazwę się zmienia.
    pub fn sprawdz_nazwe(&self, nazwa: &str, poza: Option<&str>) -> Result<String, BladNazwy> {
        let nazwa = nazwa.trim();
        if nazwa.is_empty() {
            return Err(BladNazwy::Pusta);
        }
        if nazwa.chars().count() > NAJDLUZSZA_NAZWA {
            return Err(BladNazwy::ZaDluga);
        }
        let szukany = klucz(nazwa);
        let zajeta = self
            .lista()
            .iter()
            .any(|opis| Some(opis.id.as_str()) != poza && klucz(&opis.nazwa) == szukany);
        match zajeta {
            true => Err(BladNazwy::Zajeta),
            false => Ok(nazwa.to_string()),
        }
    }

    /// Id dla nowej kategorii: jej nazwa, a gdy takie id już było (np. usunięta
    /// albo przemianowana kategoria) – z kolejnym numerem („Kawiarnie 2”).
    pub fn nowe_id(&self, nazwa: &str) -> String {
        let nazwa = nazwa.trim();
        let zajete = |id: &str| {
            czy_gotowa(id) || self.opisy.contains_key(id) || self.usuniete.contains_key(id)
        };
        if !zajete(nazwa) {
            return nazwa.to_string();
        }
        (2..)
            .map(|numer| format!("{nazwa} {numer}"))
            .find(|id| !zajete(id))
            .expect("liczb nie zabraknie")
    }
}

fn czy_gotowa(id: &str) -> bool {
    KATEGORIE.contains(&id)
}

fn klucz(nazwa: &str) -> String {
    nazwa.trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opis(id: &str, nazwa: &str) -> OpisKategorii {
        OpisKategorii {
            id: id.into(),
            nazwa: nazwa.into(),
            ikona: "paw-print".into(),
            kolor: "turkus".into(),
        }
    }

    fn nazwy(kategorie: &Kategorie) -> Vec<String> {
        kategorie
            .lista()
            .into_iter()
            .map(|opis| opis.nazwa)
            .collect()
    }

    #[test]
    fn gotowe_kategorie_maja_ikony_i_kolory_z_wyboru() {
        for (_, ikona, kolor) in WYGLAD_GOTOWYCH {
            assert!(IKONY.iter().any(|(nazwa, _)| *nazwa == ikona), "{ikona}");
            assert!(KOLORY.contains(&kolor), "{kolor}");
        }
        let mut nazwy: Vec<&str> = IKONY.iter().map(|(nazwa, _)| *nazwa).collect();
        nazwy.sort();
        nazwy.dedup();
        assert_eq!(nazwy.len(), IKONY.len());
    }

    #[test]
    fn svg_ikony_i_nieznana_jako_znak_zapytania() {
        assert!(ikona_svg("paw-print").starts_with("<svg"));
        assert_eq!(ikona_svg("nie-ma-takiej"), ikona_svg("question"));
        assert_ne!(ikona_svg("paw-print"), ikona_svg("question"));
    }

    #[test]
    fn bez_zmian_gotowy_zestaw_z_ikonami_i_kolorami() {
        let kategorie = Kategorie::default();
        assert_eq!(
            nazwy(&kategorie),
            [
                "Jedzenie",
                "Transport",
                "Dom",
                "Kawiarnie",
                "Rozrywka",
                "Zdrowie",
                "Wypłata",
                "Bez kategorii"
            ]
        );
        let jedzenie = kategorie.opis("Jedzenie");
        assert_eq!(
            (jedzenie.ikona.as_str(), jedzenie.kolor.as_str()),
            ("shopping-cart", "zielony")
        );
    }

    #[test]
    fn nowa_kategoria_przed_bez_kategorii() {
        let mut kategorie = Kategorie::default();
        kategorie.opisz(opis("Zwierzęta", "Zwierzęta"));
        assert_eq!(
            nazwy(&kategorie)[6..],
            ["Wypłata", "Zwierzęta", "Bez kategorii"]
        );
        assert_eq!(kategorie.opis("Zwierzęta").ikona, "paw-print");
    }

    #[test]
    fn zmiana_nazwy_gotowej_zostawia_id() {
        let mut kategorie = Kategorie::default();
        kategorie.opisz(OpisKategorii {
            id: "Kawiarnie".into(),
            nazwa: "Kawa".into(),
            ikona: "coffee".into(),
            kolor: "pomar".into(),
        });
        assert_eq!(nazwy(&kategorie)[3], "Kawa");
        assert_eq!(kategorie.opis("Kawiarnie").nazwa, "Kawa");
    }

    #[test]
    fn usunieta_znika_z_listy_a_wpisy_ida_do_celu() {
        let mut kategorie = Kategorie::default();
        kategorie.usun("Kawiarnie", "Jedzenie");
        assert!(!nazwy(&kategorie).contains(&"Kawiarnie".to_string()));
        assert_eq!(kategorie.docelowa("Kawiarnie"), "Jedzenie");
        assert_eq!(kategorie.docelowa("Dom"), "Dom");
    }

    #[test]
    fn usuniecie_celu_przenosi_dalej() {
        let mut kategorie = Kategorie::default();
        kategorie.usun("Kawiarnie", "Jedzenie");
        kategorie.usun("Jedzenie", "Dom");
        assert_eq!(kategorie.docelowa("Kawiarnie"), "Dom");
    }

    #[test]
    fn zapetlone_usuniecia_koncza_w_bez_kategorii() {
        let mut kategorie = Kategorie::default();
        kategorie.usun("Kawiarnie", "Jedzenie");
        kategorie.usun("Jedzenie", "Kawiarnie");
        assert_eq!(kategorie.docelowa("Kawiarnie"), "Bez kategorii");
    }

    #[test]
    fn ponowny_opis_przywraca_usunieta() {
        let mut kategorie = Kategorie::default();
        kategorie.usun("Kawiarnie", "Jedzenie");
        kategorie.opisz(kategorie.opis("Kawiarnie"));
        assert_eq!(nazwy(&kategorie)[3], "Kawiarnie");
        assert_eq!(kategorie.docelowa("Kawiarnie"), "Kawiarnie");
    }

    #[test]
    fn bez_kategorii_nie_da_sie_usunac_ani_zmienic() {
        let mut kategorie = Kategorie::default();
        kategorie.usun("Bez kategorii", "Dom");
        kategorie.opisz(opis("Bez kategorii", "Inne"));
        assert_eq!(nazwy(&kategorie).last().unwrap(), "Bez kategorii");
        assert_eq!(kategorie.docelowa("Bez kategorii"), "Bez kategorii");
    }

    #[test]
    fn ustawiona_kolejnosc_a_reszta_za_nia() {
        let mut kategorie = Kategorie::default();
        kategorie.opisz(opis("Zwierzęta", "Zwierzęta"));
        kategorie.ustaw_kolejnosc(vec![
            "Zwierzęta".into(),
            "Dom".into(),
            "Bez kategorii".into(),
            "Nieznana".into(),
        ]);
        assert_eq!(
            nazwy(&kategorie),
            [
                "Zwierzęta",
                "Dom",
                "Jedzenie",
                "Transport",
                "Kawiarnie",
                "Rozrywka",
                "Zdrowie",
                "Wypłata",
                "Bez kategorii"
            ]
        );
    }

    #[test]
    fn nieznana_kategoria_ma_nazwe_z_id_i_znak_zapytania() {
        let opis = Kategorie::default().opis("Wpływy");
        assert_eq!(
            (
                opis.nazwa.as_str(),
                opis.ikona.as_str(),
                opis.kolor.as_str()
            ),
            ("Wpływy", "question", "szary")
        );
    }

    #[test]
    fn sprawdzenie_nazwy() {
        let mut kategorie = Kategorie::default();
        kategorie.opisz(OpisKategorii {
            id: "Kawiarnie".into(),
            nazwa: "Kawa".into(),
            ikona: "coffee".into(),
            kolor: "pomar".into(),
        });
        assert_eq!(
            kategorie.sprawdz_nazwe("  Zwierzęta ", None),
            Ok("Zwierzęta".into())
        );
        assert_eq!(kategorie.sprawdz_nazwe("   ", None), Err(BladNazwy::Pusta));
        assert_eq!(
            kategorie.sprawdz_nazwe("jedzenie", None),
            Err(BladNazwy::Zajeta)
        );
        assert_eq!(
            kategorie.sprawdz_nazwe("Bez kategorii", None),
            Err(BladNazwy::Zajeta)
        );
        // stara nazwa po zmianie jest wolna
        assert_eq!(
            kategorie.sprawdz_nazwe("Kawiarnie", None),
            Ok("Kawiarnie".into())
        );
        // własna nazwa przy zmianie samej ikony nie przeszkadza
        assert_eq!(
            kategorie.sprawdz_nazwe("Kawa", Some("Kawiarnie")),
            Ok("Kawa".into())
        );
        assert_eq!(
            kategorie.sprawdz_nazwe("Ćwiczenia i siłownia!!", None),
            Err(BladNazwy::ZaDluga)
        );
        assert_eq!(
            kategorie.sprawdz_nazwe("Ćwiczenia i siłownia", None),
            Ok("Ćwiczenia i siłownia".into())
        );
    }

    #[test]
    fn nazwa_usunietej_jest_wolna() {
        let mut kategorie = Kategorie::default();
        kategorie.usun("Kawiarnie", "Jedzenie");
        assert_eq!(
            kategorie.sprawdz_nazwe("Kawiarnie", None),
            Ok("Kawiarnie".into())
        );
    }

    #[test]
    fn nowe_id_nie_powtarza_dawnych() {
        let mut kategorie = Kategorie::default();
        assert_eq!(kategorie.nowe_id(" Zwierzęta "), "Zwierzęta");
        kategorie.usun("Kawiarnie", "Jedzenie");
        assert_eq!(kategorie.nowe_id("Kawiarnie"), "Kawiarnie 2");
        kategorie.opisz(opis("Kawiarnie 2", "Kawiarnie"));
        assert_eq!(kategorie.nowe_id("Kawiarnie"), "Kawiarnie 3");
    }
}
