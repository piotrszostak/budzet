/// Dzień kalendarzowy bez strefy czasowej.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Data {
    pub rok: i32,
    pub miesiac: u32,
    pub dzien: u32,
}

impl Data {
    pub fn new(rok: i32, miesiac: u32, dzien: u32) -> Self {
        Self {
            rok,
            miesiac,
            dzien,
        }
    }

    /// Dzień kalendarzowy z liczby dni od 1970-01-01 (UTC).
    pub fn z_dni_od_1970(dni: i64) -> Data {
        // Algorytm „civil_from_days” (H. Hinnant): ery po 400 lat, rok liczony od 1 marca.
        let przesuniete = dni + 719_468;
        let era = przesuniete.div_euclid(146_097);
        let dzien_ery = przesuniete.rem_euclid(146_097);
        let rok_ery =
            (dzien_ery - dzien_ery / 1460 + dzien_ery / 36_524 - dzien_ery / 146_096) / 365;
        let dzien_roku = dzien_ery - (365 * rok_ery + rok_ery / 4 - rok_ery / 100);
        let miesiac_od_marca = (5 * dzien_roku + 2) / 153;
        let dzien = dzien_roku - (153 * miesiac_od_marca + 2) / 5 + 1;
        let miesiac = if miesiac_od_marca < 10 {
            miesiac_od_marca + 3
        } else {
            miesiac_od_marca - 9
        };
        let rok = rok_ery + era * 400 + i64::from(miesiac <= 2);
        Data::new(rok as i32, miesiac as u32, dzien as u32)
    }

    /// Czyta „dd.mm” jako ostatni taki dzień nie późniejszy niż `dzisiaj`
    /// (wydatków nie wpisuje się naprzód, więc „30.12” w listopadzie to zeszły rok).
    pub fn z_dnia_i_miesiaca(tekst: &str, dzisiaj: Data) -> Option<Data> {
        let (dzien, miesiac) = tekst.split_once('.')?;
        let w_tym_roku = Data::new(dzisiaj.rok, miesiac.parse().ok()?, dzien.parse().ok()?);
        let data = if w_tym_roku > dzisiaj {
            Data::new(dzisiaj.rok - 1, w_tym_roku.miesiac, w_tym_roku.dzien)
        } else {
            w_tym_roku
        };
        data.istnieje().then_some(data)
    }

    pub fn nazwa_miesiaca(self) -> &'static str {
        const NAZWY: [&str; 12] = [
            "Styczeń",
            "Luty",
            "Marzec",
            "Kwiecień",
            "Maj",
            "Czerwiec",
            "Lipiec",
            "Sierpień",
            "Wrzesień",
            "Październik",
            "Listopad",
            "Grudzień",
        ];
        NAZWY[(self.miesiac - 1) as usize]
    }

    /// Pierwszy dzień miesiąca przesuniętego o `o_ile` (ujemne = wstecz).
    pub fn przesun_miesiac(self, o_ile: i32) -> Data {
        let miesiace_od_zera = self.rok * 12 + self.miesiac as i32 - 1 + o_ile;
        Data::new(
            miesiace_od_zera.div_euclid(12),
            miesiace_od_zera.rem_euclid(12) as u32 + 1,
            1,
        )
    }

    /// Liczba dni od 1970-01-01; odwrotność `z_dni_od_1970`.
    pub fn dni_od_1970(self) -> i64 {
        // Algorytm „days_from_civil” (H. Hinnant): rok liczony od 1 marca, ery po 400 lat.
        let rok = i64::from(self.rok) - i64::from(self.miesiac <= 2);
        let era = rok.div_euclid(400);
        let rok_ery = rok.rem_euclid(400);
        let miesiac_od_marca = (i64::from(self.miesiac) + 9) % 12;
        let dzien_roku = (153 * miesiac_od_marca + 2) / 5 + i64::from(self.dzien) - 1;
        let dzien_ery = rok_ery * 365 + rok_ery / 4 - rok_ery / 100 + dzien_roku;
        era * 146_097 + dzien_ery - 719_468
    }

    /// Nagłówek dnia na liście: „Dziś”, „Wczoraj” albo „cz 26.11”.
    pub fn etykieta(self, dzisiaj: Data) -> String {
        const DNI_TYGODNIA: [&str; 7] = ["pn", "wt", "śr", "cz", "pt", "sb", "nd"];
        match dzisiaj.dni_od_1970() - self.dni_od_1970() {
            0 => "Dziś".to_string(),
            1 => "Wczoraj".to_string(),
            _ => format!(
                "{} {}.{:02}",
                DNI_TYGODNIA[self.dzien_tygodnia() as usize],
                self.dzien,
                self.miesiac
            ),
        }
    }

    /// 0 = poniedziałek … 6 = niedziela.
    pub fn dzien_tygodnia(self) -> u32 {
        // 1970-01-01 to czwartek (3).
        (self.dni_od_1970() + 3).rem_euclid(7) as u32
    }

    pub(crate) fn istnieje(self) -> bool {
        (1..=12).contains(&self.miesiac)
            && (1..=dni_w_miesiacu(self.rok, self.miesiac)).contains(&self.dzien)
    }
}

pub fn dni_w_miesiacu(rok: i32, miesiac: u32) -> u32 {
    match miesiac {
        2 if rok % 4 == 0 && (rok % 100 != 0 || rok % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn przesuniecie_miesiaca_przez_granice_roku() {
        let listopad = Data::new(2026, 11, 28);
        assert_eq!(listopad.przesun_miesiac(1), Data::new(2026, 12, 1));
        assert_eq!(listopad.przesun_miesiac(2), Data::new(2027, 1, 1));
        assert_eq!(listopad.przesun_miesiac(-11), Data::new(2025, 12, 1));
        assert_eq!(
            Data::new(2026, 1, 31).przesun_miesiac(-1),
            Data::new(2025, 12, 1)
        );
    }

    #[test]
    fn etykieta_dzis_i_wczoraj() {
        let dzisiaj = Data::new(2026, 11, 28);
        assert_eq!(dzisiaj.etykieta(dzisiaj), "Dziś");
        assert_eq!(Data::new(2026, 11, 27).etykieta(dzisiaj), "Wczoraj");
    }

    #[test]
    fn etykieta_wczoraj_przez_granice_miesiaca() {
        assert_eq!(
            Data::new(2026, 11, 30).etykieta(Data::new(2026, 12, 1)),
            "Wczoraj"
        );
    }

    #[test]
    fn etykieta_starszego_dnia_z_dniem_tygodnia() {
        let dzisiaj = Data::new(2026, 11, 28);
        assert_eq!(Data::new(2026, 11, 26).etykieta(dzisiaj), "cz 26.11");
        assert_eq!(Data::new(2026, 11, 5).etykieta(dzisiaj), "cz 5.11");
        assert_eq!(Data::new(2026, 2, 3).etykieta(dzisiaj), "wt 3.02");
        assert_eq!(
            Data::new(2024, 2, 29).etykieta(Data::new(2024, 3, 5)),
            "cz 29.02"
        );
    }

    #[test]
    fn dni_od_1970_na_date() {
        assert_eq!(Data::z_dni_od_1970(0), Data::new(1970, 1, 1));
        assert_eq!(Data::z_dni_od_1970(10957), Data::new(2000, 1, 1));
        assert_eq!(Data::z_dni_od_1970(19782), Data::new(2024, 2, 29));
        assert_eq!(Data::z_dni_od_1970(-1), Data::new(1969, 12, 31));
    }

    #[test]
    fn data_na_dni_od_1970() {
        assert_eq!(Data::new(1970, 1, 1).dni_od_1970(), 0);
        assert_eq!(Data::new(2000, 1, 1).dni_od_1970(), 10957);
        assert_eq!(Data::new(2024, 2, 29).dni_od_1970(), 19782);
        assert_eq!(Data::new(1969, 12, 31).dni_od_1970(), -1);
    }

    #[test]
    fn liczba_dni_w_miesiacu_z_latami_przestepnymi() {
        assert_eq!(dni_w_miesiacu(2026, 11), 30);
        assert_eq!(dni_w_miesiacu(2026, 12), 31);
        assert_eq!(dni_w_miesiacu(2026, 2), 28);
        assert_eq!(dni_w_miesiacu(2024, 2), 29);
        assert_eq!(dni_w_miesiacu(1900, 2), 28);
        assert_eq!(dni_w_miesiacu(2000, 2), 29);
    }

    #[test]
    fn dzien_tygodnia_od_poniedzialku() {
        assert_eq!(Data::new(2026, 11, 1).dzien_tygodnia(), 6); // niedziela
        assert_eq!(Data::new(2026, 11, 2).dzien_tygodnia(), 0); // poniedziałek
        assert_eq!(Data::new(2026, 12, 1).dzien_tygodnia(), 1); // wtorek
        assert_eq!(Data::new(2024, 2, 29).dzien_tygodnia(), 3); // czwartek
        assert_eq!(Data::new(2000, 1, 1).dzien_tygodnia(), 5); // sobota
        assert_eq!(Data::new(1970, 1, 1).dzien_tygodnia(), 3); // czwartek
    }
}
