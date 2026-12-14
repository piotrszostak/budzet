//! Miesięczne limity wydatków na kategorię i ich stan w danym miesiącu.

use std::cmp::Ordering;
use std::collections::HashMap;

use crate::data::{Data, dni_w_miesiacu};
use crate::kategorie::KATEGORIE;
use crate::szybki_wpis::Wpis;

/// Limity jednego miesiąca: kategoria → kwota w pełnych złotych (zawsze dodatnia).
/// Kategoria bez wpisu nie ma limitu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Limity {
    kwoty_zl: HashMap<String, i64>,
}

impl Limity {
    /// Limity na start, jak w makiecie.
    pub fn domyslne() -> Self {
        let kwoty_zl = [
            ("Jedzenie", 1000),
            ("Transport", 500),
            ("Dom", 1500),
            ("Kawiarnie", 100),
            ("Rozrywka", 200),
            ("Zdrowie", 150),
        ]
        .into_iter()
        .map(|(kategoria, kwota)| (kategoria.to_string(), kwota))
        .collect();
        Self { kwoty_zl }
    }

    pub fn kwota(&self, kategoria: &str) -> Option<i64> {
        self.kwoty_zl.get(kategoria).copied()
    }

    /// Kwota zero albo ujemna usuwa limit (pusta albo wyzerowana kratka w edycji = bez paska).
    pub fn ustaw(&mut self, kategoria: &str, kwota_zl: i64) {
        if kwota_zl > 0 {
            self.kwoty_zl.insert(kategoria.to_string(), kwota_zl);
        } else {
            self.usun(kategoria);
        }
    }

    pub fn usun(&mut self, kategoria: &str) {
        self.kwoty_zl.remove(kategoria);
    }
}

/// Kolor paska: szary, żółty albo czerwony odcinek ponad limit ze znakiem „!”.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StanLimitu {
    WNormie,
    /// Wydane ponad tempo dziś, ale nie ponad limit.
    SzybciejNizTempo,
    /// Wydane ponad limit (równo z limitem to jeszcze nie przekroczenie).
    Przekroczony,
}

/// Stan jednej kategorii z limitem w miesiącu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StanKategorii {
    pub kategoria: String,
    pub limit_zl: i64,
    /// Wydatki tej kategorii w miesiącu minus zwroty, jako liczba dodatnia (najmniej 0).
    pub wydane_zl: i64,
    /// Limit minus wydane; ujemne po przekroczeniu.
    pub zostalo_zl: i64,
    /// „Gdzie powinieneś być dziś”: limit × minione dni / dni miesiąca, w dół.
    pub tempo_dzis_zl: i64,
    pub stan: StanLimitu,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StanLimitow {
    pub kategorie: Vec<StanKategorii>,
    /// „W limitach zostało”: suma „zostało” wszystkich kategorii z limitem,
    /// więc przekroczenie jednej zmniejsza resztę; ujemne, gdy limity razem przekroczone.
    /// Wydatki kategorii bez limitu się nie liczą.
    pub zostalo_zl: i64,
    /// Dni do końca miesiąca łącznie z dzisiaj.
    pub dni_pozostale: u32,
    /// „Ok. Y zł dziennie”: zostało / dni pozostałe, w dół.
    /// Brak, gdy limity razem przekroczone (ekran pisze wtedy „przekroczone o …”).
    pub dziennie_zl: Option<i64>,
}

/// Stan limitów w miesiącu `rok`/`miesiac` widziany z dnia `dzisiaj`.
/// Miniony miesiąc jest cały za nami (tempo = limit, zero dni do końca),
/// przyszły cały przed nami (tempo = 0, wszystkie dni do końca).
pub fn policz_limity(
    limity: &Limity,
    wpisy: &[Wpis],
    rok: i32,
    miesiac: u32,
    dzisiaj: Data,
) -> StanLimitow {
    let dni_miesiaca = dni_w_miesiacu(rok, miesiac);
    // Dni od początku miesiąca do dzisiaj włącznie i dni od dzisiaj do końca włącznie.
    let (minione_dni, dni_pozostale) = match (rok, miesiac).cmp(&(dzisiaj.rok, dzisiaj.miesiac)) {
        Ordering::Less => (dni_miesiaca, 0),
        Ordering::Equal => (dzisiaj.dzien, dni_miesiaca - dzisiaj.dzien + 1),
        Ordering::Greater => (0, dni_miesiaca),
    };
    let (dni_miesiaca, minione_dni) = (i64::from(dni_miesiaca), i64::from(minione_dni));
    let mut z_limitem: Vec<(&String, &i64)> = limity.kwoty_zl.iter().collect();
    // Kolejność gotowego zestawu; nazwy spoza zestawu na końcu, alfabetycznie.
    z_limitem.sort_by_key(|(kategoria, _)| {
        let pozycja = KATEGORIE.iter().position(|gotowa| gotowa == kategoria);
        (pozycja.unwrap_or(usize::MAX), kategoria.as_str())
    });
    let kategorie = z_limitem
        .into_iter()
        .map(|(kategoria, &limit_zl)| {
            let wydane_zl = wpisy
                .iter()
                .filter(|wpis| {
                    wpis.kategoria == *kategoria
                        && wpis.data.rok == rok
                        && wpis.data.miesiac == miesiac
                })
                .map(Wpis::wydane_zl)
                .sum::<i64>()
                .max(0);
            let tempo_dzis_zl = limit_zl * minione_dni / dni_miesiaca;
            // Kwoty są całe, więc „ponad tempo w dół” to to samo co „ponad dokładne tempo”.
            let stan = if wydane_zl > limit_zl {
                StanLimitu::Przekroczony
            } else if wydane_zl > tempo_dzis_zl {
                StanLimitu::SzybciejNizTempo
            } else {
                StanLimitu::WNormie
            };
            StanKategorii {
                kategoria: kategoria.clone(),
                limit_zl,
                wydane_zl,
                zostalo_zl: limit_zl - wydane_zl,
                tempo_dzis_zl,
                stan,
            }
        })
        .collect::<Vec<_>>();
    let zostalo_zl = kategorie.iter().map(|kategoria| kategoria.zostalo_zl).sum();
    StanLimitow {
        kategorie,
        zostalo_zl,
        dni_pozostale,
        dziennie_zl: (zostalo_zl >= 0 && dni_pozostale > 0)
            .then(|| zostalo_zl / i64::from(dni_pozostale)),
    }
}

/// Propozycje limitów na miesiąc `rok`-`miesiac`: kategoria → średnia wydatków z 3 pełnych
/// miesięcy przed nim, w górę do 50 zł. Przy krótszej historii (od miesiąca pierwszego wpisu)
/// z tylu miesięcy, ile jest; bez pełnego miesiąca albo bez wydatków w kategorii – brak.
pub fn propozycje_limitow(wpisy: &[Wpis], rok: i32, miesiac: u32) -> HashMap<String, i64> {
    const MIESIECY: i64 = 3;
    const ZAOKRAGLENIE_ZL: i64 = 50;
    let numer = |rok: i32, miesiac: u32| i64::from(rok) * 12 + i64::from(miesiac) - 1;
    let ogladany = numer(rok, miesiac);
    let Some(pierwszy) = wpisy
        .iter()
        .map(|wpis| numer(wpis.data.rok, wpis.data.miesiac))
        .min()
    else {
        return HashMap::new();
    };
    let od = pierwszy.max(ogladany - MIESIECY);
    let miesiecy = ogladany - od;
    if miesiecy <= 0 {
        return HashMap::new();
    }
    let mut wydane: HashMap<String, i64> = HashMap::new();
    for wpis in wpisy {
        if (od..ogladany).contains(&numer(wpis.data.rok, wpis.data.miesiac)) {
            *wydane.entry(wpis.kategoria.clone()).or_default() += wpis.wydane_zl();
        }
    }
    let krok = ZAOKRAGLENIE_ZL * miesiecy;
    wydane
        .into_iter()
        .filter(|(_, suma_zl)| *suma_zl > 0)
        .map(|(kategoria, suma_zl)| (kategoria, (suma_zl + krok - 1) / krok * ZAOKRAGLENIE_ZL))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domyslne_limity_jak_w_makiecie() {
        let limity = Limity::domyslne();
        assert_eq!(limity.kwota("Jedzenie"), Some(1000));
        assert_eq!(limity.kwota("Transport"), Some(500));
        assert_eq!(limity.kwota("Dom"), Some(1500));
        assert_eq!(limity.kwota("Kawiarnie"), Some(100));
        assert_eq!(limity.kwota("Rozrywka"), Some(200));
        assert_eq!(limity.kwota("Zdrowie"), Some(150));
        assert_eq!(limity.kwota("Wypłata"), None);
        assert_eq!(limity.kwota("Bez kategorii"), None);
    }

    #[test]
    fn ustawienie_zmiana_i_usuniecie_kwoty() {
        let mut limity = Limity::default();
        limity.ustaw("Jedzenie", 800);
        assert_eq!(limity.kwota("Jedzenie"), Some(800));
        limity.ustaw("Jedzenie", 900);
        assert_eq!(limity.kwota("Jedzenie"), Some(900));
        limity.usun("Jedzenie");
        assert_eq!(limity.kwota("Jedzenie"), None);
    }

    #[test]
    fn kwota_zero_albo_ujemna_usuwa_limit() {
        let mut limity = Limity::domyslne();
        limity.ustaw("Jedzenie", 0);
        limity.ustaw("Transport", -50);
        assert_eq!(limity.kwota("Jedzenie"), None);
        assert_eq!(limity.kwota("Transport"), None);
    }

    fn wpis(kwota_zl: i64, kategoria: &str, data: Data) -> Wpis {
        Wpis {
            kwota_zl,
            nazwa: "x".to_string(),
            kategoria: kategoria.to_string(),
            data,
        }
    }

    fn propozycje(wpisy: &[Wpis], rok: i32, miesiac: u32) -> Vec<(String, i64)> {
        let mut lista: Vec<_> = propozycje_limitow(wpisy, rok, miesiac)
            .into_iter()
            .collect();
        lista.sort();
        lista
    }

    #[test]
    fn propozycja_to_srednia_z_trzech_miesiecy_w_gore_do_50() {
        let wpisy = [
            wpis(-800, "Jedzenie", Data::new(2026, 9, 10)),
            wpis(-950, "Jedzenie", Data::new(2026, 10, 10)),
            wpis(-1000, "Jedzenie", Data::new(2026, 11, 10)),
            wpis(-60, "Kawiarnie", Data::new(2026, 11, 3)),
            // Starszy niż 3 miesiące i bieżący miesiąc się nie liczą; wpływ też nie.
            wpis(-9000, "Jedzenie", Data::new(2026, 8, 10)),
            wpis(-500, "Jedzenie", Data::new(2026, 12, 2)),
            wpis(6000, "Wpływy", Data::new(2026, 11, 25)),
        ];
        // Jedzenie: 2 750 / 3 = 916,67 → 950; Kawiarnie: 60 / 3 = 20 → 50.
        assert_eq!(
            propozycje(&wpisy[..6], 2026, 12),
            vec![("Jedzenie".into(), 950), ("Kawiarnie".into(), 50)]
        );
        assert_eq!(
            propozycje(&wpisy, 2026, 12),
            vec![("Jedzenie".into(), 950), ("Kawiarnie".into(), 50)]
        );
    }

    #[test]
    fn krotsza_historia_liczy_z_tylu_miesiecy_ile_jest() {
        let wpisy = [
            wpis(-700, "Jedzenie", Data::new(2026, 10, 20)),
            wpis(-1000, "Jedzenie", Data::new(2026, 11, 10)),
        ];
        // Od października: 2 miesiące, 1 700 / 2 = 850.
        assert_eq!(propozycje(&wpisy, 2026, 12), vec![("Jedzenie".into(), 850)]);
    }

    #[test]
    fn bez_pelnego_miesiaca_i_bez_wydatkow_brak_propozycji() {
        let tylko_biezacy = [wpis(-100, "Jedzenie", Data::new(2026, 12, 2))];
        assert_eq!(propozycje(&tylko_biezacy, 2026, 12), vec![]);
        // Równo 1 000 zostaje 1 000 (bez dobijania o 50).
        let rowno = [wpis(-1000, "Dom", Data::new(2026, 11, 2))];
        assert_eq!(propozycje(&rowno, 2026, 12), vec![("Dom".into(), 1000)]);
        // Przełom roku: na styczeń liczy grudzień.
        assert_eq!(
            propozycje(&tylko_biezacy, 2027, 1),
            vec![("Jedzenie".into(), 100)]
        );
    }

    fn tylko(kategoria: &str, kwota_zl: i64) -> Limity {
        let mut limity = Limity::default();
        limity.ustaw(kategoria, kwota_zl);
        limity
    }

    #[test]
    fn zwrot_zmniejsza_wydane_tylko_w_swoim_miesiacu_i_nie_ponizej_zera() {
        let mut limity = tylko("Jedzenie", 1000);
        limity.ustaw("Kawiarnie", 100);
        let wpisy = [
            wpis(-200, "Jedzenie", Data::new(2026, 11, 3)),
            wpis(50, "Jedzenie", Data::new(2026, 11, 10)),
            // Zwrot z innego miesiąca się nie liczy.
            wpis(70, "Jedzenie", Data::new(2026, 10, 30)),
            // Zwrot większy niż wydatki: wydane 0, a zostało nie ponad limit.
            wpis(-20, "Kawiarnie", Data::new(2026, 11, 4)),
            wpis(30, "Kawiarnie", Data::new(2026, 11, 5)),
        ];
        let stan = policz_limity(&limity, &wpisy, 2026, 11, Data::new(2026, 11, 28));
        assert_eq!(stan.kategorie[0].wydane_zl, 150);
        assert_eq!(stan.kategorie[0].zostalo_zl, 850);
        assert_eq!(stan.kategorie[1].wydane_zl, 0);
        assert_eq!(stan.kategorie[1].zostalo_zl, 100);
        assert_eq!(stan.zostalo_zl, 950);
    }

    #[test]
    fn propozycja_liczy_wydatki_po_zwrotach() {
        let wpisy = [
            wpis(-300, "Jedzenie", Data::new(2026, 11, 10)),
            wpis(100, "Jedzenie", Data::new(2026, 11, 12)),
            wpis(-50, "Kawiarnie", Data::new(2026, 11, 3)),
            wpis(50, "Kawiarnie", Data::new(2026, 11, 4)),
        ];
        // Jedzenie: 200 → 200; Kawiarnie: 0 → bez propozycji.
        assert_eq!(propozycje(&wpisy, 2026, 12), vec![("Jedzenie".into(), 200)]);
    }

    #[test]
    fn wydane_to_tylko_wydatki_tej_kategorii_w_tym_miesiacu() {
        let wpisy = [
            wpis(-120, "Jedzenie", Data::new(2026, 11, 3)),
            wpis(-80, "Jedzenie", Data::new(2026, 11, 28)),
            wpis(6000, "Wypłata", Data::new(2026, 11, 10)),
            wpis(-300, "Transport", Data::new(2026, 11, 5)),
            wpis(-999, "Jedzenie", Data::new(2026, 10, 31)),
            wpis(-999, "Jedzenie", Data::new(2025, 11, 15)),
        ];
        let stan = policz_limity(
            &tylko("Jedzenie", 1000),
            &wpisy,
            2026,
            11,
            Data::new(2026, 11, 28),
        );
        assert_eq!(stan.kategorie.len(), 1);
        assert_eq!(stan.kategorie[0].kategoria, "Jedzenie");
        assert_eq!(stan.kategorie[0].limit_zl, 1000);
        assert_eq!(stan.kategorie[0].wydane_zl, 200);
    }

    #[test]
    fn tylko_kategorie_z_limitem_w_kolejnosci_zestawu() {
        let mut limity = Limity::domyslne();
        limity.usun("Dom");
        let stan = policz_limity(&limity, &[], 2026, 11, Data::new(2026, 11, 28));
        let nazwy: Vec<&str> = stan
            .kategorie
            .iter()
            .map(|kategoria| kategoria.kategoria.as_str())
            .collect();
        assert_eq!(
            nazwy,
            ["Jedzenie", "Transport", "Kawiarnie", "Rozrywka", "Zdrowie"]
        );
    }

    #[test]
    fn zostalo_to_limit_minus_wydane_takze_ponizej_zera() {
        let mut limity = tylko("Jedzenie", 1000);
        limity.ustaw("Kawiarnie", 100);
        let wpisy = [
            wpis(-200, "Jedzenie", Data::new(2026, 11, 3)),
            wpis(-130, "Kawiarnie", Data::new(2026, 11, 4)),
        ];
        let stan = policz_limity(&limity, &wpisy, 2026, 11, Data::new(2026, 11, 28));
        assert_eq!(stan.kategorie[0].zostalo_zl, 800);
        assert_eq!(stan.kategorie[1].zostalo_zl, -30);
    }

    #[test]
    fn tempo_dzis_to_czesc_limitu_za_minione_dni_w_dol() {
        let listopad = policz_limity(
            &tylko("Jedzenie", 1000),
            &[],
            2026,
            11,
            Data::new(2026, 11, 28),
        );
        assert_eq!(listopad.kategorie[0].tempo_dzis_zl, 933);
        let luty_przestepny =
            policz_limity(&tylko("Zdrowie", 150), &[], 2028, 2, Data::new(2028, 2, 10));
        assert_eq!(luty_przestepny.kategorie[0].tempo_dzis_zl, 51);
    }

    #[test]
    fn stan_wzgledem_tempa_i_limitu() {
        let mut limity = Limity::default();
        for kategoria in ["Jedzenie", "Transport", "Dom", "Rozrywka"] {
            limity.ustaw(kategoria, 1000);
        }
        // 28 listopada tempo to 933 zł.
        let dzien = Data::new(2026, 11, 28);
        let wpisy = [
            wpis(-933, "Jedzenie", dzien),
            wpis(-934, "Transport", dzien),
            wpis(-1000, "Dom", dzien),
            wpis(-1001, "Rozrywka", dzien),
        ];
        let stan = policz_limity(&limity, &wpisy, 2026, 11, dzien);
        let stany: Vec<StanLimitu> = stan.kategorie.iter().map(|k| k.stan).collect();
        assert_eq!(
            stany,
            [
                StanLimitu::WNormie,
                StanLimitu::SzybciejNizTempo,
                StanLimitu::SzybciejNizTempo,
                StanLimitu::Przekroczony,
            ]
        );
    }

    #[test]
    fn zbiorczo_przekroczenie_zmniejsza_reszte_a_dziennie_w_dol() {
        let mut limity = tylko("Jedzenie", 1000);
        limity.ustaw("Kawiarnie", 100);
        let wpisy = [
            wpis(-200, "Jedzenie", Data::new(2026, 11, 3)),
            wpis(-130, "Kawiarnie", Data::new(2026, 11, 4)),
            wpis(-500, "Bez kategorii", Data::new(2026, 11, 5)),
        ];
        let stan = policz_limity(&limity, &wpisy, 2026, 11, Data::new(2026, 11, 28));
        assert_eq!(stan.zostalo_zl, 770);
        assert_eq!(stan.dni_pozostale, 3);
        assert_eq!(stan.dziennie_zl, Some(256));
    }

    #[test]
    fn po_przekroczeniu_limitow_razem_nie_ma_kwoty_dziennej() {
        let wpisy = [wpis(-130, "Kawiarnie", Data::new(2026, 11, 4))];
        let stan = policz_limity(
            &tylko("Kawiarnie", 100),
            &wpisy,
            2026,
            11,
            Data::new(2026, 11, 28),
        );
        assert_eq!(stan.zostalo_zl, -30);
        assert_eq!(stan.dziennie_zl, None);
    }

    #[test]
    fn miniony_miesiac_jest_caly_za_nami() {
        let wpisy = [wpis(-950, "Jedzenie", Data::new(2026, 10, 30))];
        let stan = policz_limity(
            &tylko("Jedzenie", 1000),
            &wpisy,
            2026,
            10,
            Data::new(2026, 11, 28),
        );
        assert_eq!(stan.kategorie[0].tempo_dzis_zl, 1000);
        assert_eq!(stan.kategorie[0].stan, StanLimitu::WNormie);
        assert_eq!(stan.zostalo_zl, 50);
        assert_eq!(stan.dni_pozostale, 0);
        assert_eq!(stan.dziennie_zl, None);
    }

    #[test]
    fn przyszly_miesiac_jest_caly_przed_nami() {
        let stan = policz_limity(
            &tylko("Jedzenie", 1000),
            &[],
            2026,
            12,
            Data::new(2026, 11, 28),
        );
        assert_eq!(stan.kategorie[0].tempo_dzis_zl, 0);
        assert_eq!(stan.kategorie[0].stan, StanLimitu::WNormie);
        assert_eq!(stan.dni_pozostale, 31);
        assert_eq!(stan.dziennie_zl, Some(32));
    }
}
