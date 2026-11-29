//! Dzisiejsza data w strefie czasowej urządzenia (z czasem letnim).

use std::time::{SystemTime, UNIX_EPOCH};

use crate::data::Data;
use crate::plik_danych::Czas;

/// Bieżąca chwila (UTC) do zapisu czasu zmian.
pub fn teraz() -> Czas {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|czas| czas.as_millis() as i64)
        .unwrap_or(0);
    Czas(ms)
}

pub fn dzisiaj() -> Data {
    let sekundy = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|czas| czas.as_secs() as i64)
        .unwrap_or(0);
    data_lokalna(sekundy)
}

/// Data w strefie systemu dla chwili `sekundy` od 1970 (UTC). Strefę i czas letni podaje
/// system (`localtime_r`: na Linuksie TZ albo /etc/localtime, na Androidzie ustawienia
/// telefonu); gdy system nie odpowie, liczy w UTC.
pub fn data_lokalna(sekundy: i64) -> Data {
    let chwila: libc::time_t = sekundy;
    // SAFETY: `tm` to zwykła struktura C wypełniana przez `localtime_r`; zera są dla niej
    // poprawną wartością startową. `localtime_r` nie trzyma wskaźników po powrocie.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let wynik = unsafe { libc::localtime_r(&chwila, &mut tm) };
    if wynik.is_null() {
        return Data::z_dni_od_1970(sekundy.div_euclid(86_400));
    }
    Data::new(tm.tm_year + 1900, (tm.tm_mon + 1) as u32, tm.tm_mday as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lokalna_data_rozni_sie_od_utc_najwyzej_o_dzien() {
        // 2026-11-28T23:30:00Z = 1795908600 s (z `date -u`); strefa urządzenia w testach
        // nieznana, więc sprawdzamy tylko, że wynik to sąsiedni albo ten sam dzień.
        let lokalna = data_lokalna(1_795_908_600);
        assert!(
            [Data::new(2026, 11, 28), Data::new(2026, 11, 29)].contains(&lokalna),
            "{lokalna:?}"
        );
    }

    /// Uruchamiany ręcznie ze strefą polską, np.:
    /// `TZ='CET-1CEST,M3.5.0,M10.5.0/3' target/debug/build/budzet/*/out/budzet-* --ignored czas_lokalny`.
    #[test]
    #[ignore = "wymaga TZ ustawionej na czas polski"]
    fn w_strefie_warszawy_zima_i_lato() {
        // Zima UTC+1: 23:30 UTC to już 0:30 następnego dnia, 22:59 UTC to 23:59 tego samego.
        assert_eq!(data_lokalna(1_795_908_600), Data::new(2026, 11, 29));
        assert_eq!(data_lokalna(1_795_906_740), Data::new(2026, 11, 28));
        // Lato UTC+2: 22:30 UTC to 0:30, 21:59 UTC to 23:59.
        assert_eq!(data_lokalna(1_782_945_000), Data::new(2026, 7, 2));
        assert_eq!(data_lokalna(1_782_943_140), Data::new(2026, 7, 1));
    }
}
