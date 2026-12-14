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

/// Kategorie wpływów: wpływ w nich to wpływ, a w każdej innej – zwrot wydatku.
/// „Wpływy” to kategoria ze starszych plików danych; wpływ bez kategorii też zostaje wpływem.
const KATEGORIE_WPLYWOW: [&str; 3] = ["Wypłata", "Wpływy", BEZ_KATEGORII];

pub fn czy_kategoria_wplywow(kategoria: &str) -> bool {
    KATEGORIE_WPLYWOW.contains(&kategoria)
}

/// Gotowe słowa na start, pisane bez polskich liter (nazwa jest z nich odzierana przed porównaniem).
/// Kilka słów rozdzielonych spacją musi wystąpić w nazwie kolejno („dr max”); w nazwie
/// mogą je rozdzielać dowolne znaki niebędące literą ani cyfrą („Dr.Max”, „Super-Pharm”).
/// Drogerie są w „Dom” (chemia i kosmetyki), apteki i przychodnie w „Zdrowie”.
const GOTOWE_SLOWA: &[(&str, &str)] = &[
    // Sklepy spożywcze
    ("biedra", "Jedzenie"),
    ("biedronka", "Jedzenie"),
    ("lidl", "Jedzenie"),
    ("zabka", "Jedzenie"),
    ("kaufland", "Jedzenie"),
    ("auchan", "Jedzenie"),
    ("carrefour", "Jedzenie"),
    ("dino", "Jedzenie"),
    ("netto", "Jedzenie"),
    ("stokrotka", "Jedzenie"),
    ("lewiatan", "Jedzenie"),
    ("polomarket", "Jedzenie"),
    ("aldi", "Jedzenie"),
    ("intermarche", "Jedzenie"),
    ("intermarché", "Jedzenie"),
    ("spar", "Jedzenie"),
    ("eurospar", "Jedzenie"),
    ("delikatesy centrum", "Jedzenie"),
    ("topaz", "Jedzenie"),
    ("frisco", "Jedzenie"),
    // Jedzenie z dostawą („pyszne” samo, bo „Pyszne.pl” upraszcza się do „Pyszne”)
    ("pyszne", "Jedzenie"),
    ("glovo", "Jedzenie"),
    ("wolt", "Jedzenie"),
    ("uber eats", "Jedzenie"),
    ("bolt food", "Jedzenie"),
    // Stacje i przejazdy („circle” samo, bo uproszczona nazwa gubi „K.” na końcu)
    ("orlen", "Transport"),
    ("bp", "Transport"),
    ("shell", "Transport"),
    ("circle", "Transport"),
    ("moya", "Transport"),
    ("amic", "Transport"),
    ("lotos", "Transport"),
    ("bilet", "Transport"),
    ("uber", "Transport"),
    ("bolt", "Transport"),
    ("free now", "Transport"),
    ("freenow", "Transport"),
    ("jakdojade", "Transport"),
    ("pkp", "Transport"),
    ("intercity", "Transport"),
    ("koleo", "Transport"),
    ("mpk", "Transport"),
    ("ztm", "Transport"),
    ("polisa oc", "Transport"),
    // Kawiarnie i jedzenie na mieście
    ("kawa", "Kawiarnie"),
    ("starbucks", "Kawiarnie"),
    ("kawiarnia", "Kawiarnie"),
    ("cafe", "Kawiarnie"),
    ("pizzeria", "Kawiarnie"),
    ("restauracja", "Kawiarnie"),
    ("bar", "Kawiarnie"),
    ("bistro", "Kawiarnie"),
    ("kebab", "Kawiarnie"),
    ("sushi", "Kawiarnie"),
    ("piekarnia", "Jedzenie"),
    ("cukiernia", "Jedzenie"),
    ("warzywa", "Jedzenie"),
    ("warzywniak", "Jedzenie"),
    ("costa coffee", "Kawiarnie"),
    ("mcdonald", "Kawiarnie"),
    ("mcdonalds", "Kawiarnie"),
    ("kfc", "Kawiarnie"),
    ("pizza hut", "Kawiarnie"),
    ("burger king", "Kawiarnie"),
    ("subway", "Kawiarnie"),
    // Dom: rachunki (też z tytułu przelewu), budowlane, wyposażenie, elektronika, drogerie,
    // zakupy w sieci
    ("czynsz", "Dom"),
    ("ikea", "Dom"),
    ("prad", "Dom"),
    ("gaz", "Dom"),
    ("energia", "Dom"),
    ("internet", "Dom"),
    ("tauron", "Dom"),
    ("pge", "Dom"),
    ("enea", "Dom"),
    ("energa", "Dom"),
    ("pgnig", "Dom"),
    ("castorama", "Dom"),
    ("leroy merlin", "Dom"),
    ("obi", "Dom"),
    ("jysk", "Dom"),
    ("pepco", "Dom"),
    ("action", "Dom"),
    ("media expert", "Dom"),
    ("media markt", "Dom"),
    ("mediamarkt", "Dom"),
    ("rossmann", "Dom"),
    ("hebe", "Dom"),
    ("allegro", "Dom"),
    ("amazon", "Dom"),
    ("temu", "Dom"),
    ("zalando", "Dom"),
    // Zdrowie
    ("apteka", "Zdrowie"),
    ("doz", "Zdrowie"),
    ("gemini", "Zdrowie"),
    ("super pharm", "Zdrowie"),
    ("superpharm", "Zdrowie"),
    ("ziko", "Zdrowie"),
    ("dr max", "Zdrowie"),
    ("medicover", "Zdrowie"),
    ("luxmed", "Zdrowie"),
    ("lux med", "Zdrowie"),
    // Rozrywka i subskrypcje
    ("kino", "Rozrywka"),
    ("netflix", "Rozrywka"),
    ("spotify", "Rozrywka"),
    ("youtube", "Rozrywka"),
    ("disney", "Rozrywka"),
    ("hbo", "Rozrywka"),
    ("max com", "Rozrywka"),
    ("empik", "Rozrywka"),
    ("multikino", "Rozrywka"),
    ("cinema city", "Rozrywka"),
    ("helios", "Rozrywka"),
    ("steam", "Rozrywka"),
    ("steamgames", "Rozrywka"),
    ("playstation", "Rozrywka"),
    ("apple", "Rozrywka"),
    // Wpływy
    ("wyplata", "Wypłata"),
    ("wynagrodzenie", "Wypłata"),
    ("pensja", "Wypłata"),
    ("premia", "Wypłata"),
];

/// Kategoria nazwy wpisu, np. „biedra” → „Jedzenie”; nieznana nazwa → „Bez kategorii”.
/// Słowo musi wystąpić w całości: „kawałek” to nie „kawa”. Wygrywa słowo najbliżej
/// początku nazwy, a w tym samym miejscu dłuższe („uber eats” przed „uber”).
pub fn zgadnij_kategorie(nazwa: &str) -> &'static str {
    let nazwa = bez_polskich_liter(&nazwa.to_lowercase());
    let slowa: Vec<&str> = nazwa
        .split(|znak: char| !znak.is_alphanumeric())
        .filter(|slowo| !slowo.is_empty())
        .collect();
    (0..slowa.len())
        .find_map(|poczatek| {
            GOTOWE_SLOWA
                .iter()
                .filter(|(gotowe, _)| {
                    let gotowe: Vec<&str> = gotowe.split(' ').collect();
                    slowa[poczatek..].starts_with(&gotowe)
                })
                .max_by_key(|(gotowe, _)| gotowe.split(' ').count())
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
        self.zgadnij_z_tytulem(nazwa, "")
    }

    /// Jak `zgadnij`, ale gdy nazwa nie ma ani poprawki, ani gotowego słowa, gotowe słowa
    /// z tytułu przelewu („Czynsz listopad” → „Dom”). Poprawka na „Bez kategorii” zostaje.
    pub fn zgadnij_z_tytulem(&self, nazwa: &str, tytul: &str) -> String {
        let kategoria = match self.poprawki.get(&klucz_nazwy(nazwa)) {
            Some(kategoria) => kategoria.as_str(),
            None => match zgadnij_kategorie(nazwa) {
                BEZ_KATEGORII => zgadnij_kategorie(tytul),
                z_nazwy => z_nazwy,
            },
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
    fn ogolne_slowa_lokali_i_sklepikow_daja_kategorie() {
        for (nazwa, kategoria) in [
            ("Kawiarnia Kruk", "Kawiarnie"),
            ("Cafe Nero", "Kawiarnie"),
            ("Pizzeria Da Mario", "Kawiarnie"),
            ("Restauracja Pod Dębem", "Kawiarnie"),
            ("Bar Mleczny Przystań", "Kawiarnie"),
            ("Bistro Smaki", "Kawiarnie"),
            ("Kebab u Aliego", "Kawiarnie"),
            ("Sushi Zen", "Kawiarnie"),
            ("Piekarnia U Zosi", "Jedzenie"),
            ("Cukiernia Słodka", "Jedzenie"),
            ("Warzywa Owoce J.Nowak", "Jedzenie"),
            ("Warzywniak", "Jedzenie"),
        ] {
            assert_eq!(zgadnij_kategorie(nazwa), kategoria, "{nazwa}");
        }
        for nazwa in ["Barbara", "Barwy", "Kawiarniany Zestaw", "Cafeteria Firma"] {
            assert_eq!(zgadnij_kategorie(nazwa), BEZ_KATEGORII, "{nazwa}");
        }
    }

    #[test]
    fn sieciowki_z_banku_daja_kategorie() {
        for (nazwa, kategoria) in [
            ("Kaufland", "Jedzenie"),
            ("Auchan Polska", "Jedzenie"),
            ("Dino", "Jedzenie"),
            ("Delikatesy Centrum", "Jedzenie"),
            ("Intermarché", "Jedzenie"),
            ("BP Stacja", "Transport"),
            ("Circle K", "Transport"),
            ("Shell", "Transport"),
            ("Jakdojade", "Transport"),
            ("Free Now", "Transport"),
            ("PKP Intercity", "Transport"),
            ("MPK", "Transport"),
            ("McDonald's", "Kawiarnie"),
            ("Mcdonalds", "Kawiarnie"),
            ("KFC", "Kawiarnie"),
            ("Pizza Hut", "Kawiarnie"),
            ("Costa Coffee", "Kawiarnie"),
            ("Uber Eats", "Jedzenie"),
            ("Bolt Food", "Jedzenie"),
            ("Pyszne.pl", "Jedzenie"),
            ("Pyszne", "Jedzenie"),
            ("Glovo", "Jedzenie"),
            ("Carrefour Express", "Jedzenie"),
            ("BP-SZCZEPIN", "Transport"),
            ("Koleo", "Transport"),
            ("Leroy Merlin", "Dom"),
            ("Media Expert", "Dom"),
            ("Zalando", "Dom"),
            ("Allegro", "Dom"),
            ("Disney Plus", "Rozrywka"),
            ("Steamgames", "Rozrywka"),
            ("Apple", "Rozrywka"),
            ("Empik", "Rozrywka"),
            ("Castorama", "Dom"),
            ("Rossmann", "Dom"),
            ("Hebe", "Dom"),
            ("Super-Pharm", "Zdrowie"),
            ("Apteka DOZ", "Zdrowie"),
            ("Dr.Max", "Zdrowie"),
            ("Spotify", "Rozrywka"),
            ("HBO Max", "Rozrywka"),
            ("Max.com", "Rozrywka"),
            ("Cinema City", "Rozrywka"),
            ("Steam", "Rozrywka"),
        ] {
            assert_eq!(zgadnij_kategorie(nazwa), kategoria, "{nazwa}");
        }
    }

    #[test]
    fn dluzsze_dopasowanie_wygrywa_z_krotszym_w_tym_samym_miejscu() {
        // „uber” to Transport, ale „uber eats” to jedzenie z dostawą.
        assert_eq!(zgadnij_kategorie("Uber"), "Transport");
        assert_eq!(zgadnij_kategorie("Uber Trip"), "Transport");
        assert_eq!(zgadnij_kategorie("Uber Eats"), "Jedzenie");
        assert_eq!(zgadnij_kategorie("Bolt"), "Transport");
    }

    #[test]
    fn krotkie_i_wielowyrazowe_slowa_nie_daja_falszywych_trafien() {
        for nazwa in [
            "Max",
            "Maxi Zoo",
            "BPM Studio",
            "Abp Serwis",
            "Mpkx",
            "Circlek",
            "Costa",
            "Pizza mrożona",
            "Media",
            "Dr Kowalski",
            "Super Sklep",
            "Free",
            "Płatność kartą 26.11.2026 Nr karty 4246xx1234",
            "Płatność BLIK 25.11.2026 Nr transakcji 11111111111",
            "Card Payment",
            "Kap.odsetek od lokat",
        ] {
            assert_eq!(zgadnij_kategorie(nazwa), "Bez kategorii", "{nazwa}");
        }
    }

    #[test]
    fn nieznana_nazwa_to_bez_kategorii() {
        assert_eq!(zgadnij_kategorie("paczkomat zwrot?"), "Bez kategorii");
    }

    // --- tytuł przelewu ---

    #[test]
    fn nazwa_bez_kategorii_zgadywana_z_tytulu() {
        let pamiec = PamiecKategorii::default();
        for (tytul, kategoria) in [
            ("Czynsz listopad", "Dom"),
            ("Wynagrodzenie za październik", "Wypłata"),
            ("Wynagrodzenie netto za listopad", "Wypłata"),
            ("Pensja 11/2026", "Wypłata"),
            ("Wynagrodzenie za listopad", "Wypłata"),
            ("Premia kwartalna", "Wypłata"),
            ("Czynsz grudzień lok. 2", "Dom"),
            ("Faktura 12/2026 energia elektryczna", "Dom"),
            ("Opłata za gaz", "Dom"),
            ("FV 123/11/2026 internet", "Dom"),
            ("Polisa OC WX12345 rata 2", "Transport"),
            ("Opłata za gaz, faktura 123/2026", "Dom"),
            ("Energia elektryczna 10.2026", "Dom"),
            ("Abonament internet grudzień", "Dom"),
            (
                "Płatność BLIK 25.11.2026 Nr transakcji 11111111111 www.zabka.pl",
                "Jedzenie",
            ),
        ] {
            assert_eq!(
                pamiec.zgadnij_z_tytulem("Jan Kowalski", tytul),
                kategoria,
                "{tytul}"
            );
        }
    }

    #[test]
    fn tytul_karty_i_blik_bez_strony_nie_daje_kategorii() {
        let pamiec = PamiecKategorii::default();
        for tytul in [
            "Płatność kartą 26.11.2026 Nr karty 4246xx1234",
            "Płatność BLIK 25.11.2026 Nr transakcji 11111111111",
            "Przelew na telefon BLIK",
            "Abonament 11.2026",
            "Opłata za przedszkole",
            "Card Payment",
            "Kap.odsetek od lokat",
            "",
        ] {
            assert_eq!(
                pamiec.zgadnij_z_tytulem("Firma Krzak", tytul),
                "Bez kategorii",
                "{tytul}"
            );
        }
    }

    #[test]
    fn kategoria_z_nazwy_wygrywa_z_tytulem() {
        let pamiec = PamiecKategorii::default();
        assert_eq!(
            pamiec.zgadnij_z_tytulem("Orlen", "Czynsz listopad"),
            "Transport"
        );
    }

    #[test]
    fn poprawka_dla_nazwy_wygrywa_z_tytulem_takze_bez_kategorii() {
        let mut pamiec = PamiecKategorii::default();
        pamiec.zapamietaj("Jan Kowalski", "Rozrywka");
        assert_eq!(
            pamiec.zgadnij_z_tytulem("Jan Kowalski", "Czynsz listopad"),
            "Rozrywka"
        );
        pamiec.zapamietaj("Jan Kowalski", "Bez kategorii");
        assert_eq!(
            pamiec.zgadnij_z_tytulem("Jan Kowalski", "Czynsz listopad"),
            "Bez kategorii"
        );
    }
}
