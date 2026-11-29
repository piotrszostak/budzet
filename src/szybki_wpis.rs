//! Rozbiór linijki szybkiego wpisu „kwota, nazwa[, data]”, np. „39, biedra”.

use crate::data::Data;
use crate::kategorie::PamiecKategorii;

/// Wpis odczytany z linijki. Kwota w pełnych złotych: wydatek ujemny, wpływ dodatni.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wpis {
    pub kwota_zl: i64,
    pub nazwa: String,
    /// Nazwa kategorii z gotowego zestawu, np. „Jedzenie” albo „Bez kategorii”.
    pub kategoria: String,
    pub data: Data,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BladWpisu {
    PustaLinia,
    BrakPrzecinka,
    ZlaKwota,
    KwotaZGroszami,
    BrakNazwy,
    ZlaData,
    ZaDuzoCzesci,
}

impl BladWpisu {
    pub fn komunikat(&self) -> &'static str {
        match self {
            BladWpisu::PustaLinia => "Wpisz: kwota, nazwa",
            BladWpisu::BrakPrzecinka => "Oddziel kwotę od nazwy przecinkiem: 39, biedra",
            BladWpisu::ZlaKwota => "Kwota to pełne złote, np. 39 albo +6000",
            BladWpisu::KwotaZGroszami => "Kwoty bez groszy: 39, biedra",
            BladWpisu::BrakNazwy => "Dopisz nazwę po przecinku",
            BladWpisu::ZlaData => "Data jako dzień.miesiąc, np. 12.11",
            BladWpisu::ZaDuzoCzesci => "Za dużo przecinków: kwota, nazwa, data",
        }
    }
}

/// `dzisiaj` to data wpisu bez podanej daty i punkt odniesienia dla „dd.mm”;
/// kategoria z poprawek w `pamiec` albo z gotowych słów.
pub fn rozbierz_linie(
    linia: &str,
    dzisiaj: Data,
    pamiec: &PamiecKategorii,
) -> Result<Wpis, BladWpisu> {
    if linia.trim().is_empty() {
        return Err(BladWpisu::PustaLinia);
    }
    let czesci: Vec<&str> = linia.split(',').map(str::trim).collect();
    let (tekst_kwoty, nazwa, tekst_daty) = match czesci.as_slice() {
        [_] => return Err(BladWpisu::BrakPrzecinka),
        [kwota, nazwa] => (*kwota, *nazwa, None),
        [kwota, nazwa, data] => (*kwota, *nazwa, Some(*data)),
        _ => return Err(BladWpisu::ZaDuzoCzesci),
    };
    let kwota_zl = odczytaj_kwote(tekst_kwoty)?;
    if czy_same_cyfry(nazwa) {
        return Err(BladWpisu::KwotaZGroszami);
    }
    if nazwa.is_empty() {
        return Err(BladWpisu::BrakNazwy);
    }
    let data = match tekst_daty {
        Some(tekst) => Data::z_dnia_i_miesiaca(tekst, dzisiaj).ok_or(BladWpisu::ZlaData)?,
        None => dzisiaj,
    };
    Ok(Wpis {
        kwota_zl,
        nazwa: nazwa.to_string(),
        kategoria: pamiec.zgadnij(nazwa),
        data,
    })
}

/// „39” to wydatek −39, „+6000” to wpływ +6000; tylko pełne, dodatnie złote.
fn odczytaj_kwote(tekst: &str) -> Result<i64, BladWpisu> {
    let (znak, cyfry) = match tekst.strip_prefix('+') {
        Some(cyfry) => (1, cyfry),
        None => (-1, tekst),
    };
    if !czy_same_cyfry(cyfry) {
        return Err(BladWpisu::ZlaKwota);
    }
    match cyfry.parse::<i64>() {
        Ok(kwota) if kwota > 0 => Ok(znak * kwota),
        _ => Err(BladWpisu::ZlaKwota),
    }
}

fn czy_same_cyfry(tekst: &str) -> bool {
    !tekst.is_empty() && tekst.chars().all(|znak| znak.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DZISIAJ: Data = Data {
        rok: 2026,
        miesiac: 11,
        dzien: 28,
    };

    fn rozbierz(linia: &str, dzisiaj: Data) -> Result<Wpis, BladWpisu> {
        rozbierz_linie(linia, dzisiaj, &PamiecKategorii::default())
    }

    #[test]
    fn zapamietana_poprawka_kategorii_dla_nazwy() {
        let mut pamiec = PamiecKategorii::default();
        pamiec.zapamietaj("paczkomat", "Dom");
        assert_eq!(
            rozbierz_linie("12, paczkomat", DZISIAJ, &pamiec),
            Ok(wpis(-12, "paczkomat", "Dom", DZISIAJ))
        );
    }

    fn wpis(kwota_zl: i64, nazwa: &str, kategoria: &str, data: Data) -> Wpis {
        Wpis {
            kwota_zl,
            nazwa: nazwa.to_string(),
            kategoria: kategoria.to_string(),
            data,
        }
    }

    #[test]
    fn kwota_i_nazwa_to_wydatek_z_dzisiejsza_data() {
        assert_eq!(
            rozbierz("39, biedra", DZISIAJ),
            Ok(wpis(-39, "biedra", "Jedzenie", DZISIAJ))
        );
    }

    #[test]
    fn plus_przed_kwota_to_wplyw() {
        assert_eq!(
            rozbierz("+6000, wypłata", DZISIAJ),
            Ok(wpis(6000, "wypłata", "Wypłata", DZISIAJ))
        );
    }

    #[test]
    fn nieznana_nazwa_wplywu_to_bez_kategorii() {
        assert_eq!(
            rozbierz("+200, od mamy", DZISIAJ),
            Ok(wpis(200, "od mamy", "Bez kategorii", DZISIAJ))
        );
    }

    #[test]
    fn data_na_koncu_w_tym_roku() {
        assert_eq!(
            rozbierz("39, biedra, 12.11", DZISIAJ),
            Ok(wpis(-39, "biedra", "Jedzenie", Data::new(2026, 11, 12)))
        );
    }

    #[test]
    fn data_pozniejsza_niz_dzisiaj_to_zeszly_rok() {
        assert_eq!(
            rozbierz("150, prezent, 30.12", DZISIAJ),
            Ok(wpis(
                -150,
                "prezent",
                "Bez kategorii",
                Data::new(2025, 12, 30)
            ))
        );
    }

    #[test]
    fn nieistniejaca_data_to_blad() {
        assert_eq!(
            rozbierz("39, biedra, 31.11", DZISIAJ),
            Err(BladWpisu::ZlaData)
        );
    }

    #[test]
    fn dwudziesty_dziewiaty_lutego_tylko_w_roku_przestepnym() {
        let dzisiaj_2028 = Data::new(2028, 3, 1);
        assert_eq!(
            rozbierz("39, biedra, 29.02", dzisiaj_2028),
            Ok(wpis(-39, "biedra", "Jedzenie", Data::new(2028, 2, 29)))
        );
        assert_eq!(
            rozbierz("39, biedra, 29.02", DZISIAJ),
            Err(BladWpisu::ZlaData)
        );
    }

    #[test]
    fn trzecia_czesc_niebedaca_data_to_blad() {
        assert_eq!(
            rozbierz("39, kino, popcorn", DZISIAJ),
            Err(BladWpisu::ZlaData)
        );
    }

    #[test]
    fn spacje_wokol_czesci_sa_pomijane() {
        assert_eq!(
            rozbierz("  39 ,  biedra  ", DZISIAJ),
            Ok(wpis(-39, "biedra", "Jedzenie", DZISIAJ))
        );
    }

    #[test]
    fn pusta_linia_to_blad() {
        assert_eq!(rozbierz("   ", DZISIAJ), Err(BladWpisu::PustaLinia));
    }

    #[test]
    fn brak_przecinka_to_blad() {
        assert_eq!(
            rozbierz("39 biedra", DZISIAJ),
            Err(BladWpisu::BrakPrzecinka)
        );
    }

    #[test]
    fn pusta_nazwa_to_blad() {
        assert_eq!(rozbierz("39, ", DZISIAJ), Err(BladWpisu::BrakNazwy));
    }

    #[test]
    fn kwota_niebedaca_liczba_to_blad() {
        assert_eq!(rozbierz("dużo, biedra", DZISIAJ), Err(BladWpisu::ZlaKwota));
        assert_eq!(rozbierz("-39, biedra", DZISIAJ), Err(BladWpisu::ZlaKwota));
    }

    #[test]
    fn zero_zlotych_to_blad() {
        assert_eq!(rozbierz("0, biedra", DZISIAJ), Err(BladWpisu::ZlaKwota));
    }

    #[test]
    fn za_duza_kwota_to_blad() {
        assert_eq!(
            rozbierz("99999999999999999999, biedra", DZISIAJ),
            Err(BladWpisu::ZlaKwota)
        );
    }

    #[test]
    fn grosze_po_przecinku_to_blad_zamiast_nazwy_z_cyfr() {
        assert_eq!(
            rozbierz("39,50, biedra", DZISIAJ),
            Err(BladWpisu::KwotaZGroszami)
        );
    }

    #[test]
    fn za_duzo_czesci_to_blad() {
        assert_eq!(
            rozbierz("39, biedra, 12.11, coś", DZISIAJ),
            Err(BladWpisu::ZaDuzoCzesci)
        );
    }
}
