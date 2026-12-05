//! Możliwe duble: wydatek wpisany ręcznie, który przyszedł też z wyciągu z banku.
//!
//! Para to ręczny wydatek i wydatek z wyciągu, gdy daty różnią się najwyżej o 2 dni,
//! a kwoty najwyżej o 2 zł. Każdy wpis jest w najwyżej jednej parze. Gdy pasuje kilku
//! kandydatów, wygrywa podobna nazwa („biedra” → „Biedronka”), potem bliższa data
//! i kwota. Pary oznaczone przez użytkownika jako „Różne” nie wracają, a ich wpisy dostają
//! nową parę tylko z kandydatem o podobnej nazwie.

use std::collections::HashSet;

use crate::kategorie::bez_polskich_liter;
use crate::scalanie::ZapisanyWpis;
use crate::wczytanie_wyciagu::surowa_nazwa;

/// Para do przejrzenia: id ręcznego wpisu i id wpisu z wyciągu.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MozliwyDubel {
    pub reczny: String,
    pub z_wyciagu: String,
}

const NAJWIECEJ_DNI: i64 = 2;
const NAJWIECEJ_ZL: i64 = 2;
/// Tyle pierwszych liter musi się zgadzać, żeby nazwy uznać za podobne („bie…”).
const NAJMNIEJ_WSPOLNYCH_LITER: usize = 3;

/// Pary w kolejności ręcznych wpisów na liście.
pub fn mozliwe_duble(wpisy: &[ZapisanyWpis], rozne: &HashSet<MozliwyDubel>) -> Vec<MozliwyDubel> {
    let wydatki = |z_wyciagu: bool| {
        wpisy
            .iter()
            .enumerate()
            .filter(move |(_, zapisany)| {
                zapisany.wpis.kwota_zl < 0 && zapisany.wyciag.is_some() == z_wyciagu
            })
            .collect::<Vec<_>>()
    };
    let reczne = wydatki(false);
    let z_banku = wydatki(true);
    let odrzucone_reczne: HashSet<&str> = rozne.iter().map(|para| para.reczny.as_str()).collect();
    let odrzucone_z_banku: HashSet<&str> =
        rozne.iter().map(|para| para.z_wyciagu.as_str()).collect();

    // (podobieństwo nazw malejąco, różnica dni, różnica kwot, miejsca na liście)
    let mut kandydaci = Vec::new();
    for &(indeks_r, reczny) in &reczne {
        for &(indeks_b, bankowy) in &z_banku {
            let dni = (reczny.wpis.data.dni_od_1970() - bankowy.wpis.data.dni_od_1970()).abs();
            let zl = (reczny.wpis.kwota_zl - bankowy.wpis.kwota_zl).abs();
            if dni > NAJWIECEJ_DNI || zl > NAJWIECEJ_ZL {
                continue;
            }
            let para = MozliwyDubel {
                reczny: reczny.id.clone(),
                z_wyciagu: bankowy.id.clone(),
            };
            if rozne.contains(&para) {
                continue;
            }
            let podobienstwo = podobienstwo_nazw(reczny, bankowy);
            // Wpis z odrzuconej pary wraca tylko z kandydatem o podobnej nazwie.
            if podobienstwo == 0
                && (odrzucone_reczne.contains(reczny.id.as_str())
                    || odrzucone_z_banku.contains(bankowy.id.as_str()))
            {
                continue;
            }
            kandydaci.push((
                std::cmp::Reverse(podobienstwo),
                dni,
                zl,
                indeks_r,
                indeks_b,
                para,
            ));
        }
    }
    kandydaci.sort_by_key(|(podobienstwo, dni, zl, indeks_r, indeks_b, _)| {
        (*podobienstwo, *dni, *zl, *indeks_r, *indeks_b)
    });

    let mut uzyte_reczne = HashSet::new();
    let mut uzyte_z_banku = HashSet::new();
    let mut pary: Vec<(usize, MozliwyDubel)> = Vec::new();
    for (_, _, _, indeks_r, indeks_b, para) in kandydaci {
        if uzyte_reczne.contains(&indeks_r) || uzyte_z_banku.contains(&indeks_b) {
            continue;
        }
        uzyte_reczne.insert(indeks_r);
        uzyte_z_banku.insert(indeks_b);
        pary.push((indeks_r, para));
    }
    pary.sort_by_key(|(indeks_r, _)| *indeks_r);
    pary.into_iter().map(|(_, para)| para).collect()
}

/// Najdłuższy wspólny początek słów z nazwy ręcznego wpisu i z nazwy (także surowej,
/// z banku) wpisu z wyciągu; 0, gdy krótszy niż `NAJMNIEJ_WSPOLNYCH_LITER`.
fn podobienstwo_nazw(reczny: &ZapisanyWpis, bankowy: &ZapisanyWpis) -> usize {
    let mut nazwy_banku = vec![bankowy.wpis.nazwa.as_str()];
    if let Some(notatka) = &bankowy.notatka {
        nazwy_banku.push(surowa_nazwa(notatka));
    }
    let slowa_banku: Vec<Vec<char>> = nazwy_banku.iter().flat_map(|n| slowa(n)).collect();
    slowa(&reczny.wpis.nazwa)
        .iter()
        .flat_map(|slowo| {
            slowa_banku
                .iter()
                .map(move |inne| slowo.iter().zip(inne).take_while(|(a, b)| a == b).count())
        })
        .filter(|&wspolne| wspolne >= NAJMNIEJ_WSPOLNYCH_LITER)
        .max()
        .unwrap_or(0)
}

/// Słowa małymi literami, bez polskich znaków i bez znaków spoza liter i cyfr.
fn slowa(nazwa: &str) -> Vec<Vec<char>> {
    bez_polskich_liter(&nazwa.to_lowercase())
        .split(|znak: char| !znak.is_alphanumeric())
        .filter(|slowo| !slowo.is_empty())
        .map(|slowo| slowo.chars().collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Data;
    use crate::szybki_wpis::Wpis;

    fn reczny(id: &str, kwota_zl: i64, nazwa: &str, data: Data) -> ZapisanyWpis {
        ZapisanyWpis {
            id: id.into(),
            wpis: Wpis {
                kwota_zl,
                nazwa: nazwa.into(),
                kategoria: "Jedzenie".into(),
                data,
            },
            notatka: None,
            wyciag: None,
        }
    }

    fn z_wyciagu(id: &str, kwota_zl: i64, nazwa: &str, data: Data) -> ZapisanyWpis {
        ZapisanyWpis {
            wyciag: Some("ing-2026-11".into()),
            notatka: Some(format!("{} 2026-11-20", nazwa.to_uppercase())),
            ..reczny(id, kwota_zl, nazwa, data)
        }
    }

    fn para(reczny: &str, z_wyciagu: &str) -> MozliwyDubel {
        MozliwyDubel {
            reczny: reczny.into(),
            z_wyciagu: z_wyciagu.into(),
        }
    }

    fn duble(wpisy: &[ZapisanyWpis]) -> Vec<MozliwyDubel> {
        mozliwe_duble(wpisy, &HashSet::new())
    }

    fn dzien(dzien: u32) -> Data {
        Data::new(2026, 11, dzien)
    }

    #[test]
    fn dwa_dni_roznicy_to_para_trzy_juz_nie() {
        let wpisy = [
            reczny("r1", -40, "biedra", dzien(10)),
            z_wyciagu("b1", -40, "Biedronka", dzien(12)),
            reczny("r2", -55, "biedra", dzien(20)),
            z_wyciagu("b2", -55, "Biedronka", dzien(17)),
        ];
        assert_eq!(duble(&wpisy), vec![para("r1", "b1")]);
    }

    #[test]
    fn kwota_rozna_o_2_zl_to_para_o_3_zl_juz_nie() {
        let wpisy = [
            reczny("r1", -40, "biedra", dzien(10)),
            z_wyciagu("b1", -42, "Biedronka", dzien(10)),
            reczny("r2", -60, "biedra", dzien(20)),
            z_wyciagu("b2", -63, "Biedronka", dzien(20)),
        ];
        assert_eq!(duble(&wpisy), vec![para("r1", "b1")]);
    }

    #[test]
    fn para_przez_przelom_miesiaca() {
        let wpisy = [
            reczny("r1", -40, "biedra", Data::new(2026, 11, 30)),
            z_wyciagu("b1", -40, "Biedronka", Data::new(2026, 12, 2)),
        ];
        assert_eq!(duble(&wpisy), vec![para("r1", "b1")]);
    }

    #[test]
    fn dwa_identyczne_wydatki_jednego_dnia_kazdy_w_jednej_parze() {
        let jeden_z_banku = [
            reczny("r1", -40, "biedra", dzien(10)),
            reczny("r2", -40, "biedra", dzien(10)),
            z_wyciagu("b1", -40, "Biedronka", dzien(10)),
        ];
        assert_eq!(duble(&jeden_z_banku), vec![para("r1", "b1")]);

        let dwa_z_banku = [
            reczny("r1", -40, "biedra", dzien(10)),
            reczny("r2", -40, "biedra", dzien(10)),
            z_wyciagu("b1", -40, "Biedronka", dzien(10)),
            z_wyciagu("b2", -40, "Biedronka", dzien(10)),
        ];
        assert_eq!(
            duble(&dwa_z_banku),
            vec![para("r1", "b1"), para("r2", "b2")]
        );
    }

    #[test]
    fn wplyw_kontra_wydatek_to_nie_para() {
        let wpisy = [
            reczny("r1", 40, "zwrot", dzien(10)),
            z_wyciagu("b1", -40, "Biedronka", dzien(10)),
            reczny("r2", -60, "biedra", dzien(20)),
            z_wyciagu("b2", 60, "Biedronka", dzien(20)),
        ];
        assert_eq!(duble(&wpisy), vec![]);
    }

    #[test]
    fn dwa_z_wyciagow_i_dwa_reczne_to_nie_pary() {
        let wpisy = [
            z_wyciagu("b1", -40, "Biedronka", dzien(10)),
            z_wyciagu("b2", -40, "Biedronka", dzien(10)),
            reczny("r1", -60, "biedra", dzien(20)),
            reczny("r2", -60, "biedra", dzien(20)),
        ];
        assert_eq!(duble(&wpisy), vec![]);
    }

    #[test]
    fn para_rozne_nie_wraca() {
        let wpisy = [
            reczny("r1", -40, "biedra", dzien(10)),
            z_wyciagu("b1", -40, "Biedronka", dzien(10)),
        ];
        let rozne = HashSet::from([para("r1", "b1")]);
        assert_eq!(mozliwe_duble(&wpisy, &rozne), vec![]);
    }

    #[test]
    fn po_rozne_reczny_moze_trafic_do_innego_kandydata() {
        let wpisy = [
            reczny("r1", -40, "biedra", dzien(10)),
            z_wyciagu("b1", -40, "Biedronka", dzien(10)),
            z_wyciagu("b2", -41, "Biedronka", dzien(11)),
        ];
        let rozne = HashSet::from([para("r1", "b1")]);
        assert_eq!(mozliwe_duble(&wpisy, &rozne), vec![para("r1", "b2")]);
    }

    #[test]
    fn po_rozne_reczny_nie_wraca_z_kandydatem_o_innej_nazwie() {
        // „zabka” odrzucona ze Steam nie dostaje kolejnego Steama, tylko Żabkę.
        let wpisy = [
            reczny("r1", -33, "zabka", dzien(28)),
            z_wyciagu("b1", -31, "Steam", dzien(26)),
            z_wyciagu("b2", -34, "Steam", dzien(27)),
        ];
        let rozne = HashSet::from([para("r1", "b1")]);
        assert_eq!(mozliwe_duble(&wpisy, &rozne), vec![]);

        let z_zabka = [
            wpisy[0].clone(),
            wpisy[1].clone(),
            wpisy[2].clone(),
            z_wyciagu("b3", -32, "Żabka", dzien(29)),
        ];
        assert_eq!(mozliwe_duble(&z_zabka, &rozne), vec![para("r1", "b3")]);
    }

    #[test]
    fn po_rozne_wpis_z_banku_nie_wraca_z_recznym_o_innej_nazwie() {
        let wpisy = [
            reczny("r1", -33, "zabka", dzien(28)),
            reczny("r2", -32, "kino", dzien(27)),
            z_wyciagu("b1", -31, "Steam", dzien(26)),
        ];
        let rozne = HashSet::from([para("r1", "b1")]);
        assert_eq!(mozliwe_duble(&wpisy, &rozne), vec![]);
    }

    #[test]
    fn nazwa_rozstrzyga_przy_kilku_kandydatach() {
        // Orlen ma tę samą kwotę i datę, ale „biedra” pasuje do Biedronki.
        let wpisy = [
            reczny("r1", -40, "biedra", dzien(10)),
            z_wyciagu("b1", -40, "Orlen", dzien(10)),
            z_wyciagu("b2", -41, "Biedronka", dzien(11)),
        ];
        assert_eq!(duble(&wpisy), vec![para("r1", "b2")]);
    }

    #[test]
    fn nazwa_bez_polskich_liter_i_wielkosci_tez_pasuje() {
        let wpisy = [
            reczny("r1", -12, "zabka", dzien(10)),
            z_wyciagu("b1", -12, "Rossmann", dzien(10)),
            z_wyciagu("b2", -13, "Żabka", dzien(11)),
        ];
        assert_eq!(duble(&wpisy), vec![para("r1", "b2")]);
    }

    #[test]
    fn inna_nazwa_przy_jednym_kandydacie_nie_wyklucza_pary() {
        let wpisy = [
            reczny("r1", -40, "zakupy", dzien(10)),
            z_wyciagu("b1", -41, "Biedronka", dzien(11)),
        ];
        assert_eq!(duble(&wpisy), vec![para("r1", "b1")]);
    }

    #[test]
    fn bez_nazwy_wygrywa_blizsza_data_potem_kwota() {
        let wpisy = [
            reczny("r1", -40, "zakupy", dzien(10)),
            z_wyciagu("b1", -40, "Lidl", dzien(12)),
            z_wyciagu("b2", -42, "Biedronka", dzien(10)),
            z_wyciagu("b3", -41, "Biedronka", dzien(10)),
        ];
        assert_eq!(duble(&wpisy), vec![para("r1", "b3")]);
    }
}
