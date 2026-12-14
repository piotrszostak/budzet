//! Rozbiór linijki szybkiego wpisu „kwota, nazwa[, komentarz][, data]”,
//! np. „39, sklep” albo „39, sklep, zakupy na weekend, 12.11”.

use crate::data::Data;
use crate::kategorie::{PamiecKategorii, czy_kategoria_wplywow};

/// Wpis odczytany z linijki. Kwota w pełnych złotych: wydatek ujemny, wpływ dodatni.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wpis {
    pub kwota_zl: i64,
    pub nazwa: String,
    /// Nazwa kategorii z gotowego zestawu, np. „Jedzenie” albo „Bez kategorii”.
    pub kategoria: String,
    pub data: Data,
}

impl Wpis {
    /// Zwrot: wpływ w kategorii wydatków (np. +40 w „Jedzenie”). Odejmuje się od wydanych,
    /// a nie dolicza do wpływów; na liście wpisów zostaje zwykłym wpływem z plusem.
    pub fn czy_zwrot(&self) -> bool {
        self.kwota_zl > 0 && !czy_kategoria_wplywow(&self.kategoria)
    }

    /// Ile wpis dokłada do wydanych: wydatek dodatnio, zwrot ujemnie, wpływ zero.
    pub fn wydane_zl(&self) -> i64 {
        if self.kwota_zl < 0 || self.czy_zwrot() {
            -self.kwota_zl
        } else {
            0
        }
    }
}

/// Odczytana linijka: wpis i komentarz (trafia do notatki wpisu).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linia {
    pub wpis: Wpis,
    pub komentarz: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BladWpisu {
    PustaLinia,
    BrakPrzecinka,
    ZlaKwota,
    KwotaZGroszami,
    BrakNazwy,
    ZlaData,
}

impl BladWpisu {
    pub fn komunikat(&self) -> &'static str {
        match self {
            BladWpisu::PustaLinia => "Wpisz: kwota, nazwa",
            BladWpisu::BrakPrzecinka => "Oddziel kwotę od nazwy przecinkiem: 39, sklep",
            BladWpisu::ZlaKwota => "Kwota to pełne złote, np. 39 albo +6000",
            BladWpisu::KwotaZGroszami => "Kwoty bez groszy: 39, sklep",
            BladWpisu::BrakNazwy => "Dopisz nazwę po przecinku",
            BladWpisu::ZlaData => "Data jako dzień.miesiąc, np. 12.11",
        }
    }
}

/// `dzisiaj` to data wpisu bez podanej daty i punkt odniesienia dla „dd.mm”;
/// kategoria z poprawek w `pamiec` albo z gotowych słów. Po nazwie: komentarz
/// (może mieć przecinki), a ostatnia część wyglądająca na datę („12.11”) to data.
pub fn rozbierz_linie(
    linia: &str,
    dzisiaj: Data,
    pamiec: &PamiecKategorii,
) -> Result<Linia, BladWpisu> {
    if linia.trim().is_empty() {
        return Err(BladWpisu::PustaLinia);
    }
    let czesci: Vec<&str> = linia.split(',').map(str::trim).collect();
    let [tekst_kwoty, nazwa, reszta @ ..] = czesci.as_slice() else {
        return Err(BladWpisu::BrakPrzecinka);
    };
    let (reszta, tekst_daty) = match reszta {
        [poczatek @ .., ostatnia] if czy_wyglada_na_date(ostatnia) => (poczatek, Some(*ostatnia)),
        _ => (reszta, None),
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
    let komentarz = reszta.join(", ").trim_matches([',', ' ']).to_string();
    Ok(Linia {
        wpis: Wpis {
            kwota_zl,
            nazwa: nazwa.to_string(),
            kategoria: pamiec.zgadnij(nazwa),
            data,
        },
        komentarz: (!komentarz.is_empty()).then_some(komentarz),
    })
}

/// Linijka do edycji zapisanego wpisu, np. „39, sklep, zakupy” albo „+6000, wypłata”
/// (bez daty – data zostaje, chyba że użytkownik ją dopisze).
pub fn linijka_wpisu(wpis: &Wpis, komentarz: Option<&str>) -> String {
    let kwota = match wpis.kwota_zl {
        kwota if kwota > 0 => format!("+{kwota}"),
        kwota => (-kwota).to_string(),
    };
    match komentarz {
        Some(komentarz) => format!("{kwota}, {}, {komentarz}", wpis.nazwa),
        None => format!("{kwota}, {}", wpis.nazwa),
    }
}

/// „12.11”, „1.3”: dzień i miesiąc z kropką (czy taki dzień istnieje – sprawdza data).
fn czy_wyglada_na_date(tekst: &str) -> bool {
    tekst
        .split_once('.')
        .is_some_and(|(dzien, miesiac)| czy_same_cyfry(dzien) && czy_same_cyfry(miesiac))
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

    fn wpis_w(kwota_zl: i64, kategoria: &str) -> Wpis {
        Wpis {
            kwota_zl,
            nazwa: "x".into(),
            kategoria: kategoria.into(),
            data: DZISIAJ,
        }
    }

    #[test]
    fn zwrot_to_wplyw_w_kategorii_wydatkow() {
        assert!(wpis_w(40, "Jedzenie").czy_zwrot());
        assert!(wpis_w(15, "Zwierzęta").czy_zwrot());
        assert!(!wpis_w(-40, "Jedzenie").czy_zwrot());
        assert!(!wpis_w(6000, "Wypłata").czy_zwrot());
        assert!(!wpis_w(6000, "Wpływy").czy_zwrot());
        assert!(!wpis_w(100, "Bez kategorii").czy_zwrot());
    }

    #[test]
    fn wydane_to_wydatek_dodatnio_zwrot_ujemnie_a_wplyw_zero() {
        assert_eq!(wpis_w(-40, "Jedzenie").wydane_zl(), 40);
        assert_eq!(wpis_w(-40, "Bez kategorii").wydane_zl(), 40);
        assert_eq!(wpis_w(15, "Jedzenie").wydane_zl(), -15);
        assert_eq!(wpis_w(6000, "Wypłata").wydane_zl(), 0);
        assert_eq!(wpis_w(100, "Bez kategorii").wydane_zl(), 0);
    }

    #[test]
    fn linijka_wpisu_rozbiera_sie_z_powrotem() {
        let wydatek = Wpis {
            kwota_zl: -39,
            nazwa: "sklep".into(),
            kategoria: "Jedzenie".into(),
            data: Data::new(2026, 11, 12),
        };
        assert_eq!(
            linijka_wpisu(&wydatek, Some("na weekend")),
            "39, sklep, na weekend"
        );
        let wplyw = Wpis {
            kwota_zl: 6000,
            nazwa: "wypłata".into(),
            ..wydatek.clone()
        };
        assert_eq!(linijka_wpisu(&wplyw, None), "+6000, wypłata");
        let linia = rozbierz_linie(
            "39, sklep, na weekend",
            wydatek.data,
            &PamiecKategorii::default(),
        )
        .unwrap();
        assert_eq!(
            (
                linia.wpis.kwota_zl,
                linia.wpis.nazwa.as_str(),
                linia.wpis.data
            ),
            (-39, "sklep", wydatek.data)
        );
        assert_eq!(linia.komentarz.as_deref(), Some("na weekend"));
    }

    fn rozbierz(linia: &str, dzisiaj: Data) -> Result<Wpis, BladWpisu> {
        rozbierz_linie(linia, dzisiaj, &PamiecKategorii::default()).map(|linia| linia.wpis)
    }

    fn komentarz(linia: &str) -> Option<String> {
        rozbierz_linie(linia, DZISIAJ, &PamiecKategorii::default())
            .expect("linijka powinna się odczytać")
            .komentarz
    }

    #[test]
    fn zapamietana_poprawka_kategorii_dla_nazwy() {
        let mut pamiec = PamiecKategorii::default();
        pamiec.zapamietaj("paczkomat", "Dom");
        assert_eq!(
            rozbierz_linie("12, paczkomat", DZISIAJ, &pamiec).map(|linia| linia.wpis),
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
    fn trzecia_czesc_to_komentarz() {
        assert_eq!(
            rozbierz("39, biedronka, zakupy na weekend", DZISIAJ),
            Ok(wpis(-39, "biedronka", "Jedzenie", DZISIAJ))
        );
        assert_eq!(
            komentarz("39, biedronka, zakupy na weekend").as_deref(),
            Some("zakupy na weekend")
        );
    }

    #[test]
    fn bez_trzeciej_czesci_albo_z_sama_data_nie_ma_komentarza() {
        assert_eq!(komentarz("39, biedra"), None);
        assert_eq!(komentarz("39, biedra, 12.11"), None);
        assert_eq!(komentarz("39, biedra, "), None);
    }

    #[test]
    fn komentarz_i_data_na_koncu() {
        assert_eq!(
            rozbierz("39, biedronka, zakupy, 12.11", DZISIAJ),
            Ok(wpis(-39, "biedronka", "Jedzenie", Data::new(2026, 11, 12)))
        );
        assert_eq!(
            komentarz("39, biedronka, zakupy, 12.11").as_deref(),
            Some("zakupy")
        );
    }

    #[test]
    fn przecinki_w_komentarzu_zostaja() {
        assert_eq!(
            komentarz("39, kino, popcorn, cola").as_deref(),
            Some("popcorn, cola")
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
    fn nieistniejaca_data_po_komentarzu_to_blad() {
        assert_eq!(
            rozbierz("39, biedra, zakupy, 31.11", DZISIAJ),
            Err(BladWpisu::ZlaData)
        );
    }
}
