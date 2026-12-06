//! Gotowy zestaw kategorii i zgadywanie kategorii wpisu z jego nazwy.

use std::collections::HashMap;

use crate::zestaw_kategorii::Kategorie;

pub const BEZ_KATEGORII: &str = "Bez kategorii";

/// Gotowy zestaw w kolejności pokazywanej przy wyborze kategorii.
pub const KATEGORIE: [&str; 8] = [
    "Jedzenie",
    "Transport",
    "Dom",
    "Kawiarnie",
    "Rozrywka",
    "Zdrowie",
    "Wypłata",
    BEZ_KATEGORII,
];

/// Gotowe słowa na start, pisane bez polskich liter (nazwa jest z nich odzierana przed porównaniem).
const GOTOWE_SLOWA: &[(&str, &str)] = &[
    ("biedra", "Jedzenie"),
    ("biedronka", "Jedzenie"),
    ("lidl", "Jedzenie"),
    ("zabka", "Jedzenie"),
    ("orlen", "Transport"),
    ("bilet", "Transport"),
    ("uber", "Transport"),
    ("kawa", "Kawiarnie"),
    ("starbucks", "Kawiarnie"),
    ("czynsz", "Dom"),
    ("ikea", "Dom"),
    ("prad", "Dom"),
    ("kino", "Rozrywka"),
    ("netflix", "Rozrywka"),
    ("apteka", "Zdrowie"),
    ("wyplata", "Wypłata"),
];

/// Kategoria nazwy wpisu, np. „biedra” → „Jedzenie”; nieznana nazwa → „Bez kategorii”.
/// Słowo musi wystąpić w całości: „kawałek” to nie „kawa”.
pub fn zgadnij_kategorie(nazwa: &str) -> &'static str {
    let nazwa = bez_polskich_liter(&nazwa.to_lowercase());
    nazwa
        .split(|znak: char| !znak.is_alphanumeric())
        .find_map(|slowo| {
            GOTOWE_SLOWA
                .iter()
                .find(|(gotowe, _)| *gotowe == slowo)
                .map(|(_, kategoria)| *kategoria)
        })
        .unwrap_or(BEZ_KATEGORII)
}

/// Kategorie poprawione przez użytkownika, zapamiętane dla całej nazwy wpisu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PamiecKategorii {
    /// Klucz: nazwa bez wielkich liter, polskich znaków i spacji na brzegach.
    poprawki: HashMap<String, String>,
    /// Zestaw kategorii, żeby zgadywanie omijało usunięte (wpisy idą do ich celu).
    zestaw: Kategorie,
}

impl PamiecKategorii {
    /// Najpierw zapamiętana poprawka dla tej nazwy, potem gotowe słowa.
    pub fn zgadnij(&self, nazwa: &str) -> String {
        let kategoria = match self.poprawki.get(&klucz_nazwy(nazwa)) {
            Some(kategoria) => kategoria.as_str(),
            None => zgadnij_kategorie(nazwa),
        };
        self.zestaw.docelowa(kategoria)
    }

    pub fn ustaw_zestaw(&mut self, zestaw: Kategorie) {
        self.zestaw = zestaw;
    }

    pub fn zapamietaj(&mut self, nazwa: &str, kategoria: &str) {
        self.poprawki
            .insert(klucz_nazwy(nazwa), kategoria.to_string());
    }
}

fn klucz_nazwy(nazwa: &str) -> String {
    bez_polskich_liter(&nazwa.trim().to_lowercase())
}

pub(crate) fn bez_polskich_liter(tekst: &str) -> String {
    tekst
        .chars()
        .map(|znak| match znak {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            inny => inny,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gotowe_slowo_daje_kategorie() {
        assert_eq!(zgadnij_kategorie("biedra"), "Jedzenie");
        assert_eq!(zgadnij_kategorie("orlen"), "Transport");
        assert_eq!(zgadnij_kategorie("wypłata"), "Wypłata");
    }

    #[test]
    fn wielkosc_liter_nie_ma_znaczenia() {
        assert_eq!(zgadnij_kategorie("Biedra"), "Jedzenie");
        assert_eq!(zgadnij_kategorie("ŻABKA"), "Jedzenie");
    }

    #[test]
    fn gotowe_slowo_w_dluzszej_nazwie() {
        assert_eq!(
            zgadnij_kategorie("kawa z mlekiem owsianym na wynos"),
            "Kawiarnie"
        );
        assert_eq!(zgadnij_kategorie("netflix + spotify"), "Rozrywka");
    }

    #[test]
    fn slowo_tylko_w_calosci_nie_jako_czesc_innego() {
        assert_eq!(zgadnij_kategorie("kawałek tortu"), "Bez kategorii");
    }

    #[test]
    fn nazwa_bez_polskich_liter() {
        assert_eq!(zgadnij_kategorie("zabka"), "Jedzenie");
        assert_eq!(zgadnij_kategorie("wyplata"), "Wypłata");
    }

    #[test]
    fn pamiec_bez_poprawek_zgaduje_z_gotowych_slow() {
        let pamiec = PamiecKategorii::default();
        assert_eq!(pamiec.zgadnij("biedra"), "Jedzenie");
        assert_eq!(pamiec.zgadnij("paczkomat"), "Bez kategorii");
    }

    #[test]
    fn zapamietana_kategoria_dla_tej_samej_nazwy() {
        let mut pamiec = PamiecKategorii::default();
        pamiec.zapamietaj("paczkomat", "Dom");
        assert_eq!(pamiec.zgadnij("paczkomat"), "Dom");
        assert_eq!(pamiec.zgadnij(" Paczkomat "), "Dom");
    }

    #[test]
    fn zapamietana_kategoria_wygrywa_z_gotowym_slowem() {
        let mut pamiec = PamiecKategorii::default();
        pamiec.zapamietaj("kawa", "Jedzenie");
        assert_eq!(pamiec.zgadnij("kawa"), "Jedzenie");
    }

    #[test]
    fn zapamietana_jest_cala_nazwa_nie_pojedyncze_slowa() {
        let mut pamiec = PamiecKategorii::default();
        pamiec.zapamietaj("kawa ziarnista", "Jedzenie");
        assert_eq!(pamiec.zgadnij("kawa"), "Kawiarnie");
    }

    #[test]
    fn ponowna_poprawka_zastepuje_poprzednia() {
        let mut pamiec = PamiecKategorii::default();
        pamiec.zapamietaj("paczkomat", "Dom");
        pamiec.zapamietaj("paczkomat", "Bez kategorii");
        assert_eq!(pamiec.zgadnij("paczkomat"), "Bez kategorii");
    }

    #[test]
    fn nieznana_nazwa_to_bez_kategorii() {
        assert_eq!(zgadnij_kategorie("paczkomat zwrot?"), "Bez kategorii");
    }
}
