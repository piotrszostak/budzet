//! Sumy miesiąca i zapis kwot do pokazania na ekranie.

use crate::data::Data;
use crate::szybki_wpis::Wpis;

#[derive(Debug, PartialEq, Eq)]
pub struct PodsumowanieMiesiaca {
    pub wplywy_zl: i64,
    pub wydatki_zl: i64,
    pub bilans_zl: i64,
}

pub fn podsumuj_miesiac(wpisy: &[Wpis], rok: i32, miesiac: u32) -> PodsumowanieMiesiaca {
    let (mut wplywy_zl, mut wydatki_zl) = (0, 0);
    for wpis in wpisy
        .iter()
        .filter(|wpis| wpis.data.rok == rok && wpis.data.miesiac == miesiac)
    {
        // Zwrot zmniejsza wydatki zamiast zwiększać wpływy; bilans wychodzi ten sam.
        if wpis.kwota_zl > 0 && !wpis.czy_zwrot() {
            wplywy_zl += wpis.kwota_zl;
        } else {
            wydatki_zl += wpis.kwota_zl;
        }
    }
    PodsumowanieMiesiaca {
        wplywy_zl,
        wydatki_zl,
        bilans_zl: wplywy_zl + wydatki_zl,
    }
}

/// „−1 234 zł”, „+6 000 zł”: znak minus (U+2212), tysiące oddzielone twardą spacją.
pub fn zapis_kwoty(kwota_zl: i64) -> String {
    let znak = match kwota_zl.signum() {
        1 => "+",
        -1 => "−",
        _ => "",
    };
    format!("{znak}{} zł", z_odstepami(kwota_zl.unsigned_abs()))
}

/// Tysiące oddzielone twardą spacją: „1 234”.
fn z_odstepami(kwota_zl: u64) -> String {
    let cyfry = kwota_zl.to_string();
    let mut wynik = String::new();
    for (pozycja, cyfra) in cyfry.chars().enumerate() {
        if pozycja > 0 && (cyfry.len() - pozycja).is_multiple_of(3) {
            wynik.push('\u{a0}');
        }
        wynik.push(cyfra);
    }
    wynik
}

/// Kwota w wierszu listy: wydatek bez znaku („39”), wpływ z plusem („+6 000”), bez „zł”.
pub fn zapis_kwoty_wiersza(kwota_zl: i64) -> String {
    let znak = if kwota_zl > 0 { "+" } else { "" };
    format!("{znak}{}", z_odstepami(kwota_zl.unsigned_abs()))
}

/// Suma wszystkich wpisów danego dnia (wydatki ujemne, wpływy dodatnie).
pub fn suma_dnia(wpisy: &[Wpis], data: Data) -> i64 {
    wpisy
        .iter()
        .filter(|wpis| wpis.data == data)
        .map(|wpis| wpis.kwota_zl)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wpis(kwota_zl: i64, data: Data) -> Wpis {
        Wpis {
            kwota_zl,
            nazwa: "x".to_string(),
            kategoria: "Bez kategorii".to_string(),
            data,
        }
    }

    #[test]
    fn kwota_wiersza_wydatek_bez_znaku_wplyw_z_plusem() {
        assert_eq!(zapis_kwoty_wiersza(-39), "39");
        assert_eq!(zapis_kwoty_wiersza(-1234), "1\u{a0}234");
        assert_eq!(zapis_kwoty_wiersza(6000), "+6\u{a0}000");
    }

    #[test]
    fn suma_dnia_liczy_wydatki_i_wplywy_tylko_tego_dnia() {
        let dzien = Data::new(2026, 11, 28);
        let wpisy = [
            wpis(-39, dzien),
            wpis(-14, dzien),
            wpis(100, dzien),
            wpis(-500, Data::new(2026, 11, 27)),
            wpis(-7, Data::new(2026, 10, 28)),
        ];
        assert_eq!(suma_dnia(&wpisy, dzien), 47);
        assert_eq!(suma_dnia(&wpisy, Data::new(2026, 11, 1)), 0);
    }

    #[test]
    fn sumuje_tylko_wpisy_z_danego_miesiaca() {
        let wpisy = [
            wpis(-120, Data::new(2026, 11, 28)),
            wpis(-250, Data::new(2026, 11, 27)),
            wpis(6000, Data::new(2026, 11, 25)),
            wpis(-999, Data::new(2026, 10, 31)),
            wpis(-999, Data::new(2025, 11, 30)),
        ];
        assert_eq!(
            podsumuj_miesiac(&wpisy, 2026, 11),
            PodsumowanieMiesiaca {
                wplywy_zl: 6000,
                wydatki_zl: -370,
                bilans_zl: 5630,
            }
        );
    }

    #[test]
    fn zwrot_zmniejsza_wydatki_a_nie_zwieksza_wplywow() {
        let dzien = Data::new(2026, 11, 10);
        let w = |kwota_zl: i64, kategoria: &str, data: Data| Wpis {
            kategoria: kategoria.to_string(),
            ..wpis(kwota_zl, data)
        };
        let wpisy = [
            w(-300, "Jedzenie", dzien),
            w(40, "Jedzenie", dzien),
            w(6000, "Wypłata", dzien),
            w(500, "Wpływy", dzien),
            w(100, "Bez kategorii", dzien),
            // Zwrot z innego miesiąca się nie liczy.
            w(999, "Jedzenie", Data::new(2026, 10, 10)),
        ];
        assert_eq!(
            podsumuj_miesiac(&wpisy, 2026, 11),
            PodsumowanieMiesiaca {
                wplywy_zl: 6600,
                wydatki_zl: -260,
                bilans_zl: 6340,
            }
        );
    }

    #[test]
    fn pusty_miesiac_to_zera() {
        assert_eq!(
            podsumuj_miesiac(&[], 2026, 11),
            PodsumowanieMiesiaca {
                wplywy_zl: 0,
                wydatki_zl: 0,
                bilans_zl: 0,
            }
        );
    }

    #[test]
    fn kwoty_z_separatorem_tysiecy_i_znakiem() {
        assert_eq!(zapis_kwoty(-39), "−39 zł");
        assert_eq!(zapis_kwoty(6000), "+6\u{a0}000 zł");
        assert_eq!(zapis_kwoty(-1234567), "−1\u{a0}234\u{a0}567 zł");
        assert_eq!(zapis_kwoty(0), "0 zł");
    }
}
