//! Dane do wykresów miesiąca: kategorie (pierścień i paski), kalendarz, największe wydatki.
//! Wpływy są pomijane. Kategorie i średnia liczą wydatki minus zwroty (`Wpis::czy_zwrot`);
//! kalendarz, wydatki dnia i największe wydatki – same wydatki, jak lista w panelu dnia.
//! Kwoty wydane są tu dodatnie.

use crate::data::{Data, dni_w_miesiacu};
use crate::szybki_wpis::Wpis;

#[derive(Debug, PartialEq, Eq)]
pub struct KategoriaWydatkow {
    pub kategoria: String,
    pub wydane_zl: i64,
    pub procent: u32,
}

/// Do pierścienia (suma w środku, lista kategorii) i do pasków.
#[derive(Debug, PartialEq, Eq)]
pub struct WydatkiWedlugKategorii {
    pub suma_zl: i64,
    /// Od największej kwoty.
    pub kategorie: Vec<KategoriaWydatkow>,
}

pub fn wydatki_wedlug_kategorii(wpisy: &[Wpis], rok: i32, miesiac: u32) -> WydatkiWedlugKategorii {
    let mut kategorie: Vec<KategoriaWydatkow> = Vec::new();
    for wpis in wydatki_i_zwroty_miesiaca(wpisy, rok, miesiac) {
        match kategorie.iter_mut().find(|k| k.kategoria == wpis.kategoria) {
            Some(kategoria) => kategoria.wydane_zl += wpis.wydane_zl(),
            None => kategorie.push(KategoriaWydatkow {
                kategoria: wpis.kategoria.clone(),
                wydane_zl: wpis.wydane_zl(),
                procent: 0,
            }),
        }
    }
    // Kategoria, w której zwroty pokryły wydatki, nie ma czego pokazać na wykresie.
    kategorie.retain(|kategoria| kategoria.wydane_zl > 0);
    kategorie.sort_by_key(|kategoria| std::cmp::Reverse(kategoria.wydane_zl));
    let suma_zl = kategorie.iter().map(|k| k.wydane_zl).sum();
    let procenty = procenty_do_stu(&kategorie.iter().map(|k| k.wydane_zl).collect::<Vec<_>>());
    for (kategoria, procent) in kategorie.iter_mut().zip(procenty) {
        kategoria.procent = procent;
    }
    WydatkiWedlugKategorii { suma_zl, kategorie }
}

/// Metoda największych reszt: każdy dostaje procent zaokrąglony w dół, a brakujące do 100
/// punkty idą do kwot z największą resztą (przy równej reszcie do wcześniejszej na liście).
/// Dzięki temu procenty na liście zawsze sumują się do 100, a nie do 99 czy 101.
fn procenty_do_stu(kwoty: &[i64]) -> Vec<u32> {
    let suma: i64 = kwoty.iter().sum();
    let mut procenty: Vec<u32> = kwoty.iter().map(|k| (k * 100 / suma) as u32).collect();
    let brakuje = 100 - procenty.iter().sum::<u32>();
    let mut po_reszcie: Vec<usize> = (0..kwoty.len()).collect();
    po_reszcie.sort_by_key(|&i| std::cmp::Reverse(kwoty[i] * 100 % suma));
    for &i in po_reszcie.iter().take(brakuje as usize) {
        procenty[i] += 1;
    }
    procenty
}

/// Do siatki kalendarza z tygodniem od poniedziałku.
#[derive(Debug, PartialEq, Eq)]
pub struct KalendarzMiesiaca {
    /// 0 = poniedziałek … 6 = niedziela, czyli tyle pustych pól przed 1. dniem.
    pub dzien_tygodnia_pierwszego: u32,
    /// Pozycja 0 to 1. dzień miesiąca; tyle pozycji, ile dni ma miesiąc.
    pub wydane_dnia_zl: Vec<i64>,
}

pub fn kalendarz_miesiaca(wpisy: &[Wpis], rok: i32, miesiac: u32) -> KalendarzMiesiaca {
    let mut wydane_dnia_zl = vec![0; dni_w_miesiacu(rok, miesiac) as usize];
    for wpis in wydatki_miesiaca(wpisy, rok, miesiac) {
        wydane_dnia_zl[(wpis.data.dzien - 1) as usize] -= wpis.kwota_zl;
    }
    KalendarzMiesiaca {
        dzien_tygodnia_pierwszego: Data::new(rok, miesiac, 1).dzien_tygodnia(),
        wydane_dnia_zl,
    }
}

/// `ile` największych pojedynczych wydatków miesiąca. Przy równej kwocie pierwszy jest wpis
/// z wcześniejszą datą, a przy tej samej dacie – wcześniej dodany (sortowanie stabilne).
pub fn najwieksze_wydatki(wpisy: &[Wpis], rok: i32, miesiac: u32, ile: usize) -> Vec<&Wpis> {
    let mut wydatki: Vec<&Wpis> = wydatki_miesiaca(wpisy, rok, miesiac).collect();
    wydatki.sort_by_key(|wpis| (wpis.kwota_zl, wpis.data));
    wydatki.truncate(ile);
    wydatki
}

/// Wydatki jednego dnia (do panelu dnia z kalendarza) w kolejności listy wpisów:
/// ostatnio dodany pierwszy.
pub fn wydatki_dnia(wpisy: &[Wpis], data: Data) -> Vec<&Wpis> {
    wpisy
        .iter()
        .rev()
        .filter(|wpis| wpis.kwota_zl < 0 && wpis.data == data)
        .collect()
}

fn wydatki_miesiaca(wpisy: &[Wpis], rok: i32, miesiac: u32) -> impl Iterator<Item = &Wpis> {
    wpisy.iter().filter(move |wpis| {
        wpis.kwota_zl < 0 && wpis.data.rok == rok && wpis.data.miesiac == miesiac
    })
}

/// Wydatki i zwroty miesiąca, bez wpływów – do sum „wydane po zwrotach”.
fn wydatki_i_zwroty_miesiaca(
    wpisy: &[Wpis],
    rok: i32,
    miesiac: u32,
) -> impl Iterator<Item = &Wpis> {
    wpisy.iter().filter(move |wpis| {
        wpis.wydane_zl() != 0 && wpis.data.rok == rok && wpis.data.miesiac == miesiac
    })
}

/// Średnio wydane dziennie w miesiącu (pełne złote, połówki w górę): w bieżącym miesiącu
/// przez dni do dziś, w minionym przez wszystkie dni; przyszły miesiąc – `None`.
pub fn srednia_dzienna(wpisy: &[Wpis], rok: i32, miesiac: u32, dzisiaj: Data) -> Option<i64> {
    let dni = match (rok, miesiac).cmp(&(dzisiaj.rok, dzisiaj.miesiac)) {
        std::cmp::Ordering::Greater => return None,
        std::cmp::Ordering::Equal => dzisiaj.dzien,
        std::cmp::Ordering::Less => dni_w_miesiacu(rok, miesiac),
    } as i64;
    let wydane_zl: i64 = wydatki_i_zwroty_miesiaca(wpisy, rok, miesiac)
        .map(Wpis::wydane_zl)
        .sum::<i64>()
        .max(0);
    Some((2 * wydane_zl + dni) / (2 * dni))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srednia_dzienna_biezacego_minionego_i_przyszlego_miesiaca() {
        let wpisy = [
            wpis(-1000, "a", "Jedzenie", Data::new(2026, 12, 1)),
            wpis(-510, "b", "Dom", Data::new(2026, 12, 3)),
            wpis(2000, "wypłata", "Wpływy", Data::new(2026, 12, 2)),
            wpis(-3000, "c", "Jedzenie", Data::new(2026, 11, 10)),
        ];
        let dzisiaj = Data::new(2026, 12, 5);
        // 1 510 zł przez 5 dni; wpływ się nie liczy.
        assert_eq!(srednia_dzienna(&wpisy, 2026, 12, dzisiaj), Some(302));
        // Listopad: 3 000 zł przez 30 dni.
        assert_eq!(srednia_dzienna(&wpisy, 2026, 11, dzisiaj), Some(100));
        assert_eq!(srednia_dzienna(&wpisy, 2027, 1, dzisiaj), None);
    }

    #[test]
    fn srednia_dzienna_zaokraglona_polowki_w_gore_i_zero_bez_wydatkow() {
        let wpisy = [wpis(-5, "a", "Jedzenie", Data::new(2026, 12, 1))];
        // 5 zł / 2 dni = 2,5 → 3.
        assert_eq!(
            srednia_dzienna(&wpisy, 2026, 12, Data::new(2026, 12, 2)),
            Some(3)
        );
        assert_eq!(
            srednia_dzienna(&[], 2026, 12, Data::new(2026, 12, 2)),
            Some(0)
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

    fn kat(kategoria: &str, wydane_zl: i64, procent: u32) -> KategoriaWydatkow {
        KategoriaWydatkow {
            kategoria: kategoria.to_string(),
            wydane_zl,
            procent,
        }
    }

    #[test]
    fn kategorie_miesiaca_malejaco_bez_wplywow_i_innych_miesiecy() {
        let wpisy = [
            wpis(-50, "kawa", "Kawiarnie", Data::new(2026, 11, 3)),
            wpis(-200, "biedra", "Jedzenie", Data::new(2026, 11, 4)),
            wpis(6000, "wypłata", "Wypłata", Data::new(2026, 11, 10)),
            wpis(-100, "lidl", "Jedzenie", Data::new(2026, 11, 20)),
            wpis(-150, "bilet", "Transport", Data::new(2026, 11, 28)),
            wpis(-999, "czynsz", "Dom", Data::new(2026, 10, 31)),
            wpis(-999, "czynsz", "Dom", Data::new(2025, 11, 1)),
        ];
        assert_eq!(
            wydatki_wedlug_kategorii(&wpisy, 2026, 11),
            WydatkiWedlugKategorii {
                suma_zl: 500,
                kategorie: vec![
                    kat("Jedzenie", 300, 60),
                    kat("Transport", 150, 30),
                    kat("Kawiarnie", 50, 10),
                ],
            }
        );
    }

    #[test]
    fn zwroty_odejmuja_sie_od_kategorii_a_kategoria_bez_wydatkow_po_zwrocie_znika() {
        let listopad = Data::new(2026, 11, 5);
        let wpisy = [
            wpis(-300, "biedra", "Jedzenie", listopad),
            wpis(100, "zwrot", "Jedzenie", listopad),
            wpis(-50, "kino", "Rozrywka", listopad),
            wpis(50, "zwrot", "Rozrywka", listopad),
            wpis(-200, "bilet", "Transport", listopad),
            wpis(77, "zwrot", "Transport", Data::new(2026, 10, 5)),
        ];
        assert_eq!(
            wydatki_wedlug_kategorii(&wpisy, 2026, 11),
            WydatkiWedlugKategorii {
                suma_zl: 400,
                kategorie: vec![kat("Jedzenie", 200, 50), kat("Transport", 200, 50)],
            }
        );
    }

    #[test]
    fn zwrot_nie_jest_wydatkiem_dnia_kalendarza_ani_najwiekszym() {
        let dzien = Data::new(2026, 11, 10);
        let wpisy = [
            wpis(-20, "kawa", "Kawiarnie", dzien),
            wpis(500, "zwrot", "Dom", dzien),
        ];
        let nazwy: Vec<&str> = wydatki_dnia(&wpisy, dzien)
            .iter()
            .map(|wpis| wpis.nazwa.as_str())
            .collect();
        assert_eq!(nazwy, ["kawa"]);
        let najwieksze: Vec<&str> = najwieksze_wydatki(&wpisy, 2026, 11, 3)
            .iter()
            .map(|wpis| wpis.nazwa.as_str())
            .collect();
        assert_eq!(najwieksze, ["kawa"]);
        assert_eq!(kalendarz_miesiaca(&wpisy, 2026, 11).wydane_dnia_zl[9], 20);
    }

    #[test]
    fn srednia_dzienna_po_zwrotach_nie_ponizej_zera() {
        let wpisy = [
            wpis(-100, "a", "Jedzenie", Data::new(2026, 12, 1)),
            wpis(40, "zwrot", "Jedzenie", Data::new(2026, 12, 2)),
        ];
        let dzisiaj = Data::new(2026, 12, 2);
        assert_eq!(srednia_dzienna(&wpisy, 2026, 12, dzisiaj), Some(30));
        let wiecej_zwrotu = [wpis(40, "zwrot", "Jedzenie", Data::new(2026, 12, 2))];
        assert_eq!(srednia_dzienna(&wiecej_zwrotu, 2026, 12, dzisiaj), Some(0));
    }

    #[test]
    fn procenty_sumuja_sie_do_stu_gdy_zwykle_zaokraglenie_daje_101() {
        let listopad = Data::new(2026, 11, 5);
        let wpisy = [
            wpis(-101, "biedra", "Jedzenie", listopad),
            wpis(-99, "bilet", "Transport", listopad),
        ];
        assert_eq!(
            wydatki_wedlug_kategorii(&wpisy, 2026, 11).kategorie,
            vec![kat("Jedzenie", 101, 51), kat("Transport", 99, 49)]
        );
    }

    #[test]
    fn rowne_kwoty_w_kolejnosci_pierwszego_wpisu_a_dodatkowy_procent_dla_pierwszej() {
        let wpisy = [
            wpis(-10, "bilet", "Transport", Data::new(2026, 11, 2)),
            wpis(-10, "czynsz", "Dom", Data::new(2026, 11, 1)),
            wpis(-10, "lidl", "Jedzenie", Data::new(2026, 11, 3)),
        ];
        assert_eq!(
            wydatki_wedlug_kategorii(&wpisy, 2026, 11).kategorie,
            vec![
                kat("Transport", 10, 34),
                kat("Dom", 10, 33),
                kat("Jedzenie", 10, 33),
            ]
        );
    }

    #[test]
    fn miesiac_bez_wydatkow_to_zero_i_pusta_lista() {
        let wpisy = [wpis(6000, "wypłata", "Wypłata", Data::new(2026, 11, 10))];
        assert_eq!(
            wydatki_wedlug_kategorii(&wpisy, 2026, 11),
            WydatkiWedlugKategorii {
                suma_zl: 0,
                kategorie: vec![],
            }
        );
    }

    #[test]
    fn kalendarz_listopada_z_suma_kazdego_dnia() {
        let wpisy = [
            wpis(-20, "kawa", "Kawiarnie", Data::new(2026, 11, 1)),
            wpis(-30, "biedra", "Jedzenie", Data::new(2026, 11, 1)),
            wpis(6000, "wypłata", "Wypłata", Data::new(2026, 11, 10)),
            wpis(-15, "bilet", "Transport", Data::new(2026, 11, 10)),
            wpis(-1200, "czynsz", "Dom", Data::new(2026, 11, 30)),
            wpis(-999, "czynsz", "Dom", Data::new(2026, 10, 31)),
        ];
        #[rustfmt::skip]
        let wydane = vec![
            50, 0, 0, 0, 0, 0, 0, 0, 0, 15,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 1200,
        ];
        assert_eq!(
            kalendarz_miesiaca(&wpisy, 2026, 11),
            KalendarzMiesiaca {
                dzien_tygodnia_pierwszego: 6,
                wydane_dnia_zl: wydane,
            }
        );
    }

    #[test]
    fn kalendarz_lutego_w_roku_przestepnym() {
        let kalendarz = kalendarz_miesiaca(&[], 2024, 2);
        assert_eq!(kalendarz.dzien_tygodnia_pierwszego, 3);
        assert_eq!(kalendarz.wydane_dnia_zl, vec![0; 29]);
    }

    #[test]
    fn wydatki_dnia_jak_na_liscie_ostatnio_dodany_pierwszy_bez_wplywow() {
        let wpisy = [
            wpis(-20, "kawa", "Kawiarnie", Data::new(2026, 11, 10)),
            wpis(-30, "biedra", "Jedzenie", Data::new(2026, 11, 9)),
            wpis(6000, "wypłata", "Wypłata", Data::new(2026, 11, 10)),
            wpis(-15, "bilet", "Transport", Data::new(2026, 11, 10)),
            wpis(-99, "kino", "Rozrywka", Data::new(2026, 10, 10)),
        ];
        let nazwy: Vec<&str> = wydatki_dnia(&wpisy, Data::new(2026, 11, 10))
            .iter()
            .map(|wpis| wpis.nazwa.as_str())
            .collect();
        assert_eq!(nazwy, ["bilet", "kawa"]);
        assert!(wydatki_dnia(&wpisy, Data::new(2026, 11, 11)).is_empty());
    }

    #[test]
    fn najwieksze_wydatki_miesiaca_od_najwiekszego_bez_wplywow() {
        let wpisy = [
            wpis(-20, "kawa", "Kawiarnie", Data::new(2026, 11, 1)),
            wpis(6000, "wypłata", "Wypłata", Data::new(2026, 11, 10)),
            wpis(-1200, "czynsz", "Dom", Data::new(2026, 11, 30)),
            wpis(-5000, "ikea", "Dom", Data::new(2026, 10, 31)),
            wpis(-15, "bilet", "Transport", Data::new(2026, 11, 10)),
            wpis(-300, "biedra", "Jedzenie", Data::new(2026, 11, 12)),
        ];
        let nazwy: Vec<&str> = najwieksze_wydatki(&wpisy, 2026, 11, 3)
            .iter()
            .map(|wpis| wpis.nazwa.as_str())
            .collect();
        assert_eq!(nazwy, ["czynsz", "biedra", "kawa"]);
    }

    #[test]
    fn rowne_kwoty_najpierw_wczesniejsza_data_potem_wczesniej_dodany() {
        let wpisy = [
            wpis(-40, "kino", "Rozrywka", Data::new(2026, 11, 20)),
            wpis(-40, "lidl", "Jedzenie", Data::new(2026, 11, 5)),
            wpis(-40, "uber", "Transport", Data::new(2026, 11, 20)),
            wpis(-40, "apteka", "Zdrowie", Data::new(2026, 11, 5)),
        ];
        let nazwy: Vec<&str> = najwieksze_wydatki(&wpisy, 2026, 11, 5)
            .iter()
            .map(|wpis| wpis.nazwa.as_str())
            .collect();
        assert_eq!(nazwy, ["lidl", "apteka", "kino", "uber"]);
    }
}
