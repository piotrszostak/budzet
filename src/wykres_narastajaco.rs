//! Serie do wykresu wydatków narastająco: wybrany miesiąc, zeszły miesiąc i tempo limitów.
//! Element `i` każdej serii to wartość na koniec dnia `i + 1`.

use crate::data::{Data, dni_w_miesiacu};
use crate::szybki_wpis::Wpis;

/// Seria kończy się na dniu `dzisiaj`, gdy to bieżący miesiąc.
pub fn wydatki_narastajaco(wpisy: &[Wpis], rok: i32, miesiac: u32, dzisiaj: Data) -> Vec<i64> {
    let mut narastajaco = 0;
    (1..=dni_w_miesiacu(rok, miesiac))
        .take_while(|&dzien| Data::new(rok, miesiac, dzien) <= dzisiaj)
        .map(|dzien| {
            narastajaco += wpisy
                .iter()
                .filter(|wpis| wpis.data == Data::new(rok, miesiac, dzien))
                .map(Wpis::wydane_zl)
                .sum::<i64>();
            narastajaco
        })
        .collect()
}

/// Cały miesiąc przed (`rok`, `miesiac`); `None`, gdy nie ma w nim żadnego wydatku.
pub fn zeszly_miesiac_narastajaco(wpisy: &[Wpis], rok: i32, miesiac: u32) -> Option<Vec<i64>> {
    let zeszly = Data::new(rok, miesiac, 1).przesun_miesiac(-1);
    let ostatni_dzien = Data::new(
        zeszly.rok,
        zeszly.miesiac,
        dni_w_miesiacu(zeszly.rok, zeszly.miesiac),
    );
    let seria = wydatki_narastajaco(wpisy, zeszly.rok, zeszly.miesiac, ostatni_dzien);
    let byly_wydatki = seria.last().is_some_and(|&suma| suma > 0);
    byly_wydatki.then_some(seria)
}

/// Suma limitów rozłożona równo na dni miesiąca, zaokrąglona do pełnych zł.
pub fn tempo_limitow(suma_limitow_zl: i64, rok: i32, miesiac: u32) -> Vec<i64> {
    let dni = i64::from(dni_w_miesiacu(rok, miesiac));
    (1..=dni)
        .map(|dzien| (2 * suma_limitow_zl * dzien + dni) / (2 * dni))
        .collect()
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
    fn miniony_miesiac_narasta_przez_wszystkie_dni() {
        let wpisy = [
            wpis(-10, Data::new(2026, 2, 1)),
            wpis(-5, Data::new(2026, 2, 3)),
            wpis(-7, Data::new(2026, 2, 3)),
            wpis(-100, Data::new(2026, 2, 28)),
        ];
        let mut oczekiwane = vec![10, 10, 22];
        oczekiwane.extend([22; 24]);
        oczekiwane.push(122);
        assert_eq!(
            wydatki_narastajaco(&wpisy, 2026, 2, Data::new(2026, 11, 28)),
            oczekiwane
        );
    }

    #[test]
    fn wplywy_nie_zmniejszaja_wydatkow() {
        let wpisy = [
            wpis(-30, Data::new(2026, 4, 1)),
            wpis(5000, Data::new(2026, 4, 2)),
        ];
        assert_eq!(
            wydatki_narastajaco(&wpisy, 2026, 4, Data::new(2026, 11, 28)),
            vec![30; 30]
        );
    }

    #[test]
    fn zwrot_zmniejsza_wydatki_narastajaco() {
        let zwrot = Wpis {
            kategoria: "Jedzenie".to_string(),
            ..wpis(10, Data::new(2026, 4, 2))
        };
        let wpisy = [wpis(-30, Data::new(2026, 4, 1)), zwrot];
        assert_eq!(
            wydatki_narastajaco(&wpisy, 2026, 4, Data::new(2026, 4, 3)),
            vec![30, 20, 20]
        );
    }

    #[test]
    fn biezacy_miesiac_konczy_sie_na_dzisiaj() {
        let wpisy = [
            wpis(-12, Data::new(2026, 11, 2)),
            wpis(-99, Data::new(2026, 11, 20)),
        ];
        assert_eq!(
            wydatki_narastajaco(&wpisy, 2026, 11, Data::new(2026, 11, 4)),
            vec![0, 12, 12, 12]
        );
    }

    #[test]
    fn przyszly_miesiac_nie_ma_punktow() {
        let wpisy = [wpis(-12, Data::new(2026, 12, 1))];
        assert_eq!(
            wydatki_narastajaco(&wpisy, 2026, 12, Data::new(2026, 11, 28)),
            Vec::<i64>::new()
        );
    }

    #[test]
    fn zeszly_miesiac_stycznia_to_caly_grudzien_poprzedniego_roku() {
        let wpisy = [
            wpis(-40, Data::new(2025, 12, 2)),
            wpis(-1, Data::new(2025, 12, 31)),
            wpis(-500, Data::new(2026, 1, 1)),
        ];
        let mut oczekiwane = vec![0, 40];
        oczekiwane.extend([40; 28]);
        oczekiwane.push(41);
        assert_eq!(
            zeszly_miesiac_narastajaco(&wpisy, 2026, 1),
            Some(oczekiwane)
        );
    }

    #[test]
    fn zeszly_miesiac_bez_wydatkow_nie_ma_serii() {
        let wpisy = [
            wpis(6000, Data::new(2026, 10, 10)),
            wpis(-20, Data::new(2026, 11, 1)),
        ];
        assert_eq!(zeszly_miesiac_narastajaco(&wpisy, 2026, 11), None);
    }

    #[test]
    fn tempo_limitow_rosnie_rowno_i_konczy_sie_na_sumie() {
        // 1000 zł na 30 dni: 33,33 → 33; 66,67 → 67; 100 → 100; …; 1000.
        let tempo = tempo_limitow(1000, 2026, 11);
        assert_eq!(tempo.len(), 30);
        assert_eq!(&tempo[..3], &[33, 67, 100]);
        assert_eq!(tempo[14], 500);
        assert_eq!(tempo[29], 1000);
    }

    #[test]
    fn tempo_limitow_polowa_zlotego_w_gore() {
        // 14 zł na 28 dni lutego 2026: dzień 1 → 0,5 zł → 1 zł, dzień 3 → 1,5 zł → 2 zł.
        let tempo = tempo_limitow(14, 2026, 2);
        assert_eq!(tempo.len(), 28);
        assert_eq!(&tempo[..3], &[1, 1, 2]);
    }
}
