//! Co pokazuje lista wpisów miesiąca: kolejność, filtr kategorii i komentarz w wierszu.

use std::cmp::Reverse;

use crate::scalanie::ZapisanyWpis;
use crate::szybki_wpis::Wpis;
use crate::wczytanie_wyciagu::komentarz_z_notatki;

/// Komentarz wpisany przez użytkownika do pokazania w wierszu listy; opis z banku się nie liczy.
pub fn komentarz_w_wierszu(zapisany: &ZapisanyWpis) -> Option<&str> {
    komentarz_z_notatki(zapisany.notatka.as_deref()?, zapisany.wyciag.is_some())
}

/// Indeksy (w `wpisy`) wpisów miesiąca do pokazania: najnowszy dzień na górze,
/// w obrębie dnia ostatnio dodany pierwszy; `filtr` zostawia jedną kategorię.
pub fn wpisy_listy(wpisy: &[Wpis], rok: i32, miesiac: u32, filtr: Option<&str>) -> Vec<usize> {
    let mut indeksy: Vec<usize> = wpisy
        .iter()
        .enumerate()
        .filter(|(_, wpis)| z_miesiaca(wpis, rok, miesiac))
        .filter(|(_, wpis)| filtr.is_none_or(|kategoria| wpis.kategoria == kategoria))
        .map(|(indeks, _)| indeks)
        .collect();
    indeksy.sort_by_key(|&indeks| Reverse((wpisy[indeks].data, indeks)));
    indeksy
}

/// Kategorie, które mają wpisy w miesiącu, w kolejności `kolejnosc` (inne na końcu).
pub fn kategorie_miesiaca(
    wpisy: &[Wpis],
    rok: i32,
    miesiac: u32,
    kolejnosc: &[&str],
) -> Vec<String> {
    let mut kategorie: Vec<String> = Vec::new();
    for wpis in wpisy.iter().filter(|wpis| z_miesiaca(wpis, rok, miesiac)) {
        if !kategorie.contains(&wpis.kategoria) {
            kategorie.push(wpis.kategoria.clone());
        }
    }
    let miejsce = |kategoria: &String| {
        kolejnosc
            .iter()
            .position(|id| id == kategoria)
            .unwrap_or(kolejnosc.len())
    };
    kategorie.sort_by_key(miejsce);
    kategorie
}

fn z_miesiaca(wpis: &Wpis, rok: i32, miesiac: u32) -> bool {
    wpis.data.rok == rok && wpis.data.miesiac == miesiac
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Data;
    use crate::kategorie::KATEGORIE;

    fn zapisany(notatka: Option<&str>, z_wyciagu: bool) -> ZapisanyWpis {
        ZapisanyWpis {
            id: "a1".into(),
            wpis: wpis("biedra", "Jedzenie", 11, 28),
            notatka: notatka.map(str::to_string),
            wyciag: z_wyciagu.then(|| "ing-1".to_string()),
        }
    }

    #[test]
    fn w_wierszu_tylko_komentarz_uzytkownika_bez_opisu_z_banku() {
        assert_eq!(
            komentarz_w_wierszu(&zapisany(Some("na weekend"), false)),
            Some("na weekend")
        );
        assert_eq!(
            komentarz_w_wierszu(&zapisany(Some("BIEDRONKA 1234 · −39,99 zł"), true)),
            None
        );
        assert_eq!(
            komentarz_w_wierszu(&zapisany(Some("mleko\nBIEDRONKA 1234"), true)),
            Some("mleko")
        );
        assert_eq!(komentarz_w_wierszu(&zapisany(None, false)), None);
    }

    fn wpis(nazwa: &str, kategoria: &str, miesiac: u32, dzien: u32) -> Wpis {
        Wpis {
            kwota_zl: -10,
            nazwa: nazwa.to_string(),
            kategoria: kategoria.to_string(),
            data: Data::new(2026, miesiac, dzien),
        }
    }

    fn przyklad() -> Vec<Wpis> {
        vec![
            wpis("lidl", "Jedzenie", 11, 26),        // 0
            wpis("orlen", "Transport", 11, 28),      // 1
            wpis("kwiaty", "Bez kategorii", 10, 30), // 2
            wpis("biedra", "Jedzenie", 11, 28),      // 3
            wpis("kino", "Rozrywka", 11, 27),        // 4
        ]
    }

    #[test]
    fn najnowszy_dzien_na_gorze_w_dniu_ostatnio_dodany_pierwszy() {
        assert_eq!(wpisy_listy(&przyklad(), 2026, 11, None), vec![3, 1, 4, 0]);
    }

    #[test]
    fn filtr_zostawia_jedna_kategorie() {
        assert_eq!(
            wpisy_listy(&przyklad(), 2026, 11, Some("Jedzenie")),
            vec![3, 0]
        );
        assert_eq!(
            wpisy_listy(&przyklad(), 2026, 11, Some("Zdrowie")),
            Vec::<usize>::new()
        );
    }

    #[test]
    fn kategorie_miesiaca_w_kolejnosci_zestawu_bez_powtorzen() {
        let mut wpisy = przyklad();
        wpisy.push(wpis("coś", "Własna", 11, 1));
        assert_eq!(
            kategorie_miesiaca(&wpisy, 2026, 11, &KATEGORIE),
            vec!["Jedzenie", "Transport", "Rozrywka", "Własna"]
        );
    }

    #[test]
    fn kategorie_miesiaca_w_kolejnosci_ustawionej_przez_uzytkownika() {
        let mut wpisy = przyklad();
        wpisy.push(wpis("coś", "Własna", 11, 1));
        assert_eq!(
            kategorie_miesiaca(&wpisy, 2026, 11, &["Własna", "Rozrywka", "Jedzenie"]),
            vec!["Własna", "Rozrywka", "Jedzenie", "Transport"]
        );
    }
}
