//! Składanie jednego budżetu ze zmian zapisanych w plikach kilku urządzeń.
//!
//! Przy tej samej rzeczy (wpis o tym samym `id`, limit tej samej kategorii w tym samym
//! miesiącu, poprawka tej samej nazwy) wygrywa późniejsza zmiana; przy równym czasie –
//! urządzenie o dalszej w alfabecie nazwie, żeby wynik był wszędzie taki sam.
//! Wyciąg o tym samym `id` liczy się raz (opis z późniejszej zmiany, miejsce z pierwszej).

use std::collections::{HashMap, HashSet};

use crate::duble::MozliwyDubel;
use crate::kategorie::PamiecKategorii;
use crate::limity::Limity;
use crate::plik_danych::{Czas, WczytanyWyciag, Zmiana};
use crate::szybki_wpis::Wpis;
use crate::zestaw_kategorii::Kategorie;

/// Zmiany odczytane z pliku jednego urządzenia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlikUrzadzenia {
    pub urzadzenie: String,
    pub zmiany: Vec<Zmiana>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZapisanyWpis {
    pub id: String,
    pub wpis: Wpis,
    pub notatka: Option<String>,
    /// Id wyciągu, z którego wpis pochodzi.
    pub wyciag: Option<String>,
}

/// Limity ustawione w kolejnych miesiącach; limit działa od swojego miesiąca w górę.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LimityMiesieczne {
    /// (rok, miesiąc, kategoria) → kwota; 0 = od tego miesiąca bez limitu.
    ustawione: HashMap<(i32, u32, String), i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Dane {
    /// Wpisy w kolejności dodania (pierwszej zmiany danego `id`).
    pub wpisy: Vec<ZapisanyWpis>,
    pub limity: LimityMiesieczne,
    pub pamiec: PamiecKategorii,
    /// Wczytane wyciągi w kolejności pierwszego wczytania, każdy raz.
    pub wyciagi: Vec<WczytanyWyciag>,
    /// Surowa nazwa z banku → nazwa poprawiona przez użytkownika.
    pub nazwy_z_banku: HashMap<String, String>,
    /// Pary możliwych dubli oznaczone „Różne” (bez cofniętych).
    pub rozne: HashSet<MozliwyDubel>,
    /// Wpisy z wyciągów usunięte pojedynczo – nie wracają z kolejnych wyciągów.
    /// Usunięte przez cofnięcie całego wyciągu tu nie trafiają: wrócą z ponownym wczytaniem.
    pub usuniete_z_wyciagow: HashSet<String>,
    pub kategorie: Kategorie,
}

pub fn scal(pliki: &[PlikUrzadzenia]) -> Dane {
    // Kolejność stosowania: czas, potem nazwa urządzenia, potem miejsce w pliku –
    // zmiana stosowana później nadpisuje wcześniejszą.
    let mut zmiany: Vec<(Czas, &str, usize, &Zmiana)> = pliki
        .iter()
        .flat_map(|plik| {
            plik.zmiany.iter().enumerate().map(|(indeks, zmiana)| {
                (
                    czas_zmiany(zmiana),
                    plik.urzadzenie.as_str(),
                    indeks,
                    zmiana,
                )
            })
        })
        .collect();
    zmiany.sort_by(|a, b| (a.0, a.1, a.2).cmp(&(b.0, b.1, b.2)));

    let mut kolejnosc_dodania: Vec<&str> = Vec::new();
    let mut aktualne: HashMap<&str, Option<ZapisanyWpis>> = HashMap::new();
    let mut dane = Dane::default();
    // Do odróżnienia usunięcia pojedynczego od cofnięcia wyciągu: cofnięcie zapisuje
    // usunięcia i wyciąg z liczbą wpisów 0 z jednym czasem.
    let mut wyciag_wpisu: HashMap<&str, &str> = HashMap::new();
    let mut czas_usuniecia: HashMap<&str, Czas> = HashMap::new();
    let mut cofniecia_wyciagow: HashSet<(&str, Czas)> = HashSet::new();
    for (_, _, _, zmiana) in zmiany {
        match zmiana {
            Zmiana::Wpis {
                id,
                wpis,
                notatka,
                wyciag,
                ..
            } => {
                if !aktualne.contains_key(id.as_str()) {
                    kolejnosc_dodania.push(id);
                }
                match wyciag {
                    Some(wyciag) => wyciag_wpisu.insert(id, wyciag),
                    None => wyciag_wpisu.remove(id.as_str()),
                };
                aktualne.insert(
                    id,
                    Some(ZapisanyWpis {
                        id: id.clone(),
                        wpis: wpis.clone(),
                        notatka: notatka.clone(),
                        wyciag: wyciag.clone(),
                    }),
                );
            }
            Zmiana::Usuniecie { id, czas } => {
                if !aktualne.contains_key(id.as_str()) {
                    kolejnosc_dodania.push(id);
                }
                aktualne.insert(id, None);
                czas_usuniecia.insert(id, *czas);
            }
            Zmiana::Limit {
                rok,
                miesiac,
                kategoria,
                kwota_zl,
                ..
            } => {
                dane.limity
                    .ustawione
                    .insert((*rok, *miesiac, kategoria.clone()), *kwota_zl);
            }
            Zmiana::PoprawkaKategorii {
                nazwa, kategoria, ..
            } => dane.pamiec.zapamietaj(nazwa, kategoria),
            Zmiana::Wyciag { wyciag, czas } => {
                if wyciag.liczba_wpisow == 0 {
                    cofniecia_wyciagow.insert((&wyciag.id, *czas));
                }
                match dane
                    .wyciagi
                    .iter_mut()
                    .find(|wczytany| wczytany.id == wyciag.id)
                {
                    Some(wczytany) => *wczytany = wyciag.clone(),
                    None => dane.wyciagi.push(wyciag.clone()),
                }
            }
            Zmiana::NazwaZBanku { surowa, nazwa, .. } => {
                dane.nazwy_z_banku.insert(surowa.clone(), nazwa.clone());
            }
            Zmiana::Rozne {
                reczny,
                z_wyciagu,
                cofniete,
                ..
            } => {
                let para = MozliwyDubel {
                    reczny: reczny.clone(),
                    z_wyciagu: z_wyciagu.clone(),
                };
                match cofniete {
                    true => dane.rozne.remove(&para),
                    false => dane.rozne.insert(para),
                };
            }
            Zmiana::OpisKategorii { opis, .. } => dane.kategorie.opisz(opis.clone()),
            Zmiana::UsunietaKategoria { id, cel, .. } => dane.kategorie.usun(id, cel),
            Zmiana::KolejnoscKategorii { ids, .. } => dane.kategorie.ustaw_kolejnosc(ids.clone()),
        }
    }
    // Usunięte kategorie: wpisy w kategorii docelowej, limity znikają, zgadywanie omija.
    for zapisany in aktualne.values_mut().flatten() {
        zapisany.wpis.kategoria = dane.kategorie.docelowa(&zapisany.wpis.kategoria);
    }
    dane.limity
        .ustawione
        .retain(|(_, _, kategoria), _| !dane.kategorie.czy_usunieta(kategoria));
    dane.pamiec.ustaw_zestaw(dane.kategorie.clone());
    dane.usuniete_z_wyciagow = aktualne
        .iter()
        .filter(|(_, stan)| stan.is_none())
        .filter_map(|(id, _)| {
            let wyciag = wyciag_wpisu.get(id)?;
            let czas = czas_usuniecia.get(id)?;
            (!cofniecia_wyciagow.contains(&(*wyciag, *czas))).then(|| id.to_string())
        })
        .collect();
    dane.wpisy = kolejnosc_dodania
        .into_iter()
        .filter_map(|id| aktualne.remove(id).flatten())
        .collect();
    dane
}

pub fn czas_zmiany(zmiana: &Zmiana) -> Czas {
    match zmiana {
        Zmiana::Wpis { czas, .. }
        | Zmiana::Usuniecie { czas, .. }
        | Zmiana::Limit { czas, .. }
        | Zmiana::PoprawkaKategorii { czas, .. }
        | Zmiana::Wyciag { czas, .. }
        | Zmiana::NazwaZBanku { czas, .. }
        | Zmiana::Rozne { czas, .. }
        | Zmiana::OpisKategorii { czas, .. }
        | Zmiana::UsunietaKategoria { czas, .. }
        | Zmiana::KolejnoscKategorii { czas, .. } => *czas,
    }
}

impl LimityMiesieczne {
    pub fn czy_puste(&self) -> bool {
        self.ustawione.is_empty()
    }

    /// Limity obowiązujące w miesiącu: dla każdej kategorii ostatnio ustawiony
    /// w tym albo wcześniejszym miesiącu.
    pub fn na_miesiac(&self, rok: i32, miesiac: u32) -> Limity {
        let mut ostatnie: HashMap<&str, ((i32, u32), i64)> = HashMap::new();
        for ((rok_limitu, miesiac_limitu, kategoria), kwota_zl) in &self.ustawione {
            let kiedy = (*rok_limitu, *miesiac_limitu);
            if kiedy > (rok, miesiac) {
                continue;
            }
            let ostatni = ostatnie.entry(kategoria).or_insert((kiedy, *kwota_zl));
            if kiedy > ostatni.0 {
                *ostatni = (kiedy, *kwota_zl);
            }
        }
        let mut limity = Limity::default();
        for (kategoria, (_, kwota_zl)) in ostatnie {
            limity.ustaw(kategoria, kwota_zl);
        }
        limity
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Data;
    use crate::plik_danych::WczytanyWyciag;
    use crate::wyciag::Bank;

    fn wpis(id: &str, kwota_zl: i64, nazwa: &str, czas: i64) -> Zmiana {
        Zmiana::Wpis {
            id: id.into(),
            wpis: Wpis {
                kwota_zl,
                nazwa: nazwa.into(),
                kategoria: "Jedzenie".into(),
                data: Data::new(2026, 11, 28),
            },
            notatka: None,
            wyciag: None,
            czas: Czas(czas),
        }
    }

    fn wyciag(id: &str, plik: &str, czas: i64) -> Zmiana {
        Zmiana::Wyciag {
            wyciag: WczytanyWyciag {
                id: id.into(),
                bank: Bank::Ing,
                pierwszy_dzien: Data::new(2026, 11, 1),
                ostatni_dzien: Data::new(2026, 11, 28),
                plik: plik.into(),
                liczba_wpisow: 3,
            },
            czas: Czas(czas),
        }
    }

    fn usuniecie(id: &str, czas: i64) -> Zmiana {
        Zmiana::Usuniecie {
            id: id.into(),
            czas: Czas(czas),
        }
    }

    fn limit(miesiac: u32, kategoria: &str, kwota_zl: i64, czas: i64) -> Zmiana {
        Zmiana::Limit {
            rok: 2026,
            miesiac,
            kategoria: kategoria.into(),
            kwota_zl,
            czas: Czas(czas),
        }
    }

    fn plik(urzadzenie: &str, zmiany: Vec<Zmiana>) -> PlikUrzadzenia {
        PlikUrzadzenia {
            urzadzenie: urzadzenie.into(),
            zmiany,
        }
    }

    fn nazwy(dane: &Dane) -> Vec<(&str, i64)> {
        dane.wpisy
            .iter()
            .map(|zapisany| (zapisany.wpis.nazwa.as_str(), zapisany.wpis.kwota_zl))
            .collect()
    }

    #[test]
    fn wpisy_z_dwoch_urzadzen_w_kolejnosci_dodania() {
        let dane = scal(&[
            plik(
                "telefon",
                vec![wpis("t1", -39, "biedra", 100), wpis("t2", -12, "kawa", 300)],
            ),
            plik("laptop", vec![wpis("l1", -2000, "czynsz", 200)]),
        ]);
        assert_eq!(
            nazwy(&dane),
            vec![("biedra", -39), ("czynsz", -2000), ("kawa", -12)]
        );
    }

    #[test]
    fn pozniejsza_zmiana_wygrywa_a_miejsce_na_liscie_zostaje() {
        let dane = scal(&[
            plik(
                "telefon",
                vec![wpis("a", -39, "biedra", 100), wpis("b", -12, "kawa", 150)],
            ),
            // Laptop poprawił „biedra” później – kwota z laptopa, kolejność z dodania.
            plik("laptop", vec![wpis("a", -45, "biedronka", 400)]),
        ]);
        assert_eq!(nazwy(&dane), vec![("biedronka", -45), ("kawa", -12)]);
    }

    #[test]
    fn starsza_zmiana_z_drugiego_urzadzenia_przegrywa() {
        let dane = scal(&[
            plik(
                "telefon",
                vec![
                    wpis("a", -39, "biedra", 100),
                    wpis("a", -45, "biedronka", 500),
                ],
            ),
            plik("laptop", vec![wpis("a", -40, "lidl", 300)]),
        ]);
        assert_eq!(nazwy(&dane), vec![("biedronka", -45)]);
    }

    #[test]
    fn usuniecie_i_cofniecie() {
        let usuniety = scal(&[
            plik(
                "telefon",
                vec![wpis("a", -39, "biedra", 100), wpis("b", -12, "kawa", 150)],
            ),
            plik("laptop", vec![usuniecie("a", 200)]),
        ]);
        assert_eq!(nazwy(&usuniety), vec![("kawa", -12)]);

        // „Cofnij” zapisuje wpis ponownie, później niż usunięcie.
        let przywrocony = scal(&[plik(
            "telefon",
            vec![
                wpis("a", -39, "biedra", 100),
                wpis("b", -12, "kawa", 150),
                usuniecie("a", 200),
                wpis("a", -39, "biedra", 210),
            ],
        )]);
        assert_eq!(nazwy(&przywrocony), vec![("biedra", -39), ("kawa", -12)]);
    }

    #[test]
    fn zmiana_starsza_niz_usuniecie_nie_przywraca_wpisu() {
        let dane = scal(&[
            plik(
                "telefon",
                vec![wpis("a", -39, "biedra", 100), usuniecie("a", 500)],
            ),
            plik("laptop", vec![wpis("a", -45, "biedronka", 300)]),
        ]);
        assert!(dane.wpisy.is_empty());
    }

    #[test]
    fn rowny_czas_rozstrzyga_nazwa_urzadzenia_niezaleznie_od_kolejnosci_plikow() {
        let telefon = plik("telefon", vec![wpis("a", -39, "z telefonu", 100)]);
        let laptop = plik("laptop", vec![wpis("a", -40, "z laptopa", 100)]);
        let jeden = scal(&[telefon.clone(), laptop.clone()]);
        let drugi = scal(&[laptop, telefon]);
        assert_eq!(nazwy(&jeden), vec![("z telefonu", -39)]);
        assert_eq!(jeden, drugi);
    }

    #[test]
    fn limit_dziala_od_swojego_miesiaca_w_gore() {
        let dane = scal(&[plik(
            "telefon",
            vec![
                limit(10, "Jedzenie", 1000, 100),
                limit(10, "Dom", 1500, 100),
                limit(11, "Jedzenie", 1200, 200),
                limit(12, "Dom", 0, 300),
            ],
        )]);
        let wrzesien = dane.limity.na_miesiac(2026, 9);
        assert_eq!(wrzesien.kwota("Jedzenie"), None);
        let pazdziernik = dane.limity.na_miesiac(2026, 10);
        assert_eq!(pazdziernik.kwota("Jedzenie"), Some(1000));
        assert_eq!(pazdziernik.kwota("Dom"), Some(1500));
        let listopad = dane.limity.na_miesiac(2026, 11);
        assert_eq!(listopad.kwota("Jedzenie"), Some(1200));
        assert_eq!(listopad.kwota("Dom"), Some(1500));
        let grudzien = dane.limity.na_miesiac(2026, 12);
        assert_eq!(grudzien.kwota("Jedzenie"), Some(1200));
        assert_eq!(grudzien.kwota("Dom"), None);
        // Nowy rok kopiuje ostatnie limity z poprzedniego.
        assert_eq!(
            dane.limity.na_miesiac(2027, 1).kwota("Jedzenie"),
            Some(1200)
        );
    }

    #[test]
    fn limit_tego_samego_miesiaca_z_dwoch_urzadzen() {
        let dane = scal(&[
            plik("telefon", vec![limit(11, "Jedzenie", 900, 300)]),
            plik("laptop", vec![limit(11, "Jedzenie", 1100, 200)]),
        ]);
        assert_eq!(
            dane.limity.na_miesiac(2026, 11).kwota("Jedzenie"),
            Some(900)
        );
        assert!(!dane.limity.czy_puste());
        assert!(scal(&[]).limity.czy_puste());
    }

    #[test]
    fn najnowsza_poprawka_kategorii_wygrywa() {
        let poprawka = |kategoria: &str, czas: i64| Zmiana::PoprawkaKategorii {
            nazwa: "Żabka".into(),
            kategoria: kategoria.into(),
            czas: Czas(czas),
        };
        let dane = scal(&[
            plik("telefon", vec![poprawka("Kawiarnie", 300)]),
            plik(
                "laptop",
                vec![poprawka("Jedzenie", 100), poprawka("Dom", 200)],
            ),
        ]);
        assert_eq!(dane.pamiec.zgadnij("zabka"), "Kawiarnie");
    }

    fn wyciagi(dane: &Dane) -> Vec<(&str, &str)> {
        dane.wyciagi
            .iter()
            .map(|wyciag| (wyciag.id.as_str(), wyciag.plik.as_str()))
            .collect()
    }

    #[test]
    fn ten_sam_wyciag_z_dwoch_urzadzen_liczy_sie_raz() {
        let dane = scal(&[
            plik(
                "telefon",
                vec![
                    wyciag("ing-1", "lista-1.csv", 100),
                    wyciag("rev-1", "revolut.csv", 300),
                ],
            ),
            // Laptop wczytał ten sam wyciąg później (np. drugi raz z folderu „Wyciągi”).
            plik("laptop", vec![wyciag("ing-1", "lista-1 (1).csv", 200)]),
        ]);
        assert_eq!(
            wyciagi(&dane),
            vec![("ing-1", "lista-1 (1).csv"), ("rev-1", "revolut.csv")]
        );
        assert!(scal(&[]).wyciagi.is_empty());
    }

    #[test]
    fn pozniejsza_nazwa_z_banku_wygrywa() {
        let nazwa = |surowa: &str, nazwa: &str, czas: i64| Zmiana::NazwaZBanku {
            surowa: surowa.into(),
            nazwa: nazwa.into(),
            czas: Czas(czas),
        };
        let dane = scal(&[
            plik(
                "telefon",
                vec![
                    nazwa("ŻABKA Z1234 K.1 WROCŁAW", "Żabka pod domem", 300),
                    nazwa("BIEDRONKA 123", "Biedronka", 100),
                ],
            ),
            plik(
                "laptop",
                vec![
                    nazwa("ŻABKA Z1234 K.1 WROCŁAW", "Żabka", 200),
                    nazwa("BIEDRONKA 123", "biedra", 400),
                ],
            ),
        ]);
        assert_eq!(dane.nazwy_z_banku.len(), 2);
        assert_eq!(
            dane.nazwy_z_banku
                .get("ŻABKA Z1234 K.1 WROCŁAW")
                .map(String::as_str),
            Some("Żabka pod domem")
        );
        assert_eq!(
            dane.nazwy_z_banku.get("BIEDRONKA 123").map(String::as_str),
            Some("biedra")
        );
    }

    #[test]
    fn znacznik_wyciagu_przy_wpisie_z_ostatniej_zmiany() {
        let z_wyciagu = |nazwa: &str, czas: i64, znacznik: Option<&str>| Zmiana::Wpis {
            id: "w1".into(),
            wpis: Wpis {
                kwota_zl: -40,
                nazwa: nazwa.into(),
                kategoria: "Jedzenie".into(),
                data: Data::new(2026, 11, 27),
            },
            notatka: None,
            wyciag: znacznik.map(str::to_string),
            czas: Czas(czas),
        };
        let wczytany = scal(&[plik(
            "telefon",
            vec![z_wyciagu("Żabka", 100, Some("ing-1"))],
        )]);
        assert_eq!(wczytany.wpisy[0].wyciag.as_deref(), Some("ing-1"));
        // Linijka opisuje cały wpis: późniejsza zmiana bez znacznika go nie ma
        // (aplikacja przenosi znacznik przy każdej zmianie wpisu).
        let zmieniony = scal(&[plik(
            "telefon",
            vec![
                z_wyciagu("Żabka", 100, Some("ing-1")),
                z_wyciagu("Żabka", 200, None),
            ],
        )]);
        assert_eq!(zmieniony.wpisy[0].wyciag, None);
    }

    fn opis(id: &str, nazwa: &str, czas: i64) -> Zmiana {
        Zmiana::OpisKategorii {
            opis: crate::zestaw_kategorii::OpisKategorii {
                id: id.into(),
                nazwa: nazwa.into(),
                ikona: "paw-print".into(),
                kolor: "turkus".into(),
            },
            czas: Czas(czas),
        }
    }

    fn usunieta(id: &str, cel: &str, czas: i64) -> Zmiana {
        Zmiana::UsunietaKategoria {
            id: id.into(),
            cel: cel.into(),
            czas: Czas(czas),
        }
    }

    fn kategorie_wpisow(dane: &Dane) -> Vec<&str> {
        dane.wpisy
            .iter()
            .map(|zapisany| zapisany.wpis.kategoria.as_str())
            .collect()
    }

    #[test]
    fn wpisy_usunietej_kategorii_przechodza_do_celu_takze_dopisane_pozniej_gdzie_indziej() {
        let dane = scal(&[
            plik(
                "laptop",
                vec![
                    wpis("l1", -39, "biedra", 100),
                    usunieta("Jedzenie", "Dom", 200),
                ],
            ),
            plik("telefon", vec![wpis("t1", -12, "lidl", 300)]),
        ]);
        assert_eq!(kategorie_wpisow(&dane), ["Dom", "Dom"]);
        assert!(dane.kategorie.czy_usunieta("Jedzenie"));
    }

    #[test]
    fn nowszy_opis_przywraca_kategorie_i_jej_wpisy() {
        let dane = scal(&[
            plik(
                "laptop",
                vec![
                    wpis("l1", -39, "biedra", 100),
                    usunieta("Jedzenie", "Dom", 200),
                ],
            ),
            plik("telefon", vec![opis("Jedzenie", "Jedzenie", 300)]),
        ]);
        assert_eq!(kategorie_wpisow(&dane), ["Jedzenie"]);
    }

    #[test]
    fn starszy_opis_nie_przywraca_usunietej() {
        let dane = scal(&[
            plik(
                "laptop",
                vec![
                    wpis("l1", -39, "biedra", 100),
                    usunieta("Jedzenie", "Dom", 300),
                ],
            ),
            plik("telefon", vec![opis("Jedzenie", "Żarcie", 200)]),
        ]);
        assert_eq!(kategorie_wpisow(&dane), ["Dom"]);
    }

    #[test]
    fn najnowszy_opis_kategorii_wygrywa() {
        let dane = scal(&[
            plik("laptop", vec![opis("Zwierzęta", "Zwierzaki", 300)]),
            plik("telefon", vec![opis("Zwierzęta", "Zwierzęta", 200)]),
        ]);
        assert_eq!(dane.kategorie.opis("Zwierzęta").nazwa, "Zwierzaki");
    }

    #[test]
    fn limit_usunietej_kategorii_znika_a_po_przywroceniu_wraca() {
        let usunieta_teraz = scal(&[plik(
            "laptop",
            vec![
                limit(11, "Kawiarnie", 100, 100),
                usunieta("Kawiarnie", "Jedzenie", 200),
            ],
        )]);
        assert_eq!(
            usunieta_teraz
                .limity
                .na_miesiac(2026, 11)
                .kwota("Kawiarnie"),
            None
        );
        assert_eq!(
            usunieta_teraz.limity.na_miesiac(2026, 11).kwota("Jedzenie"),
            None
        );
        let przywrocona = scal(&[plik(
            "laptop",
            vec![
                limit(11, "Kawiarnie", 100, 100),
                usunieta("Kawiarnie", "Jedzenie", 200),
                opis("Kawiarnie", "Kawiarnie", 300),
            ],
        )]);
        assert_eq!(
            przywrocona.limity.na_miesiac(2026, 11).kwota("Kawiarnie"),
            Some(100)
        );
    }

    #[test]
    fn zgadywanie_omija_usunieta_kategorie() {
        let dane = scal(&[plik(
            "laptop",
            vec![
                Zmiana::PoprawkaKategorii {
                    nazwa: "U Zdzicha".into(),
                    kategoria: "Kawiarnie".into(),
                    czas: Czas(100),
                },
                usunieta("Kawiarnie", "Jedzenie", 200),
            ],
        )]);
        assert_eq!(dane.pamiec.zgadnij("u zdzicha"), "Jedzenie");
        // gotowe słowo „kawa” też trafia do celu
        assert_eq!(dane.pamiec.zgadnij("kawa"), "Jedzenie");
    }

    #[test]
    fn najnowsza_kolejnosc_kategorii_wygrywa() {
        let kolejnosc = |ids: &[&str], czas: i64| Zmiana::KolejnoscKategorii {
            ids: ids.iter().map(|id| id.to_string()).collect(),
            czas: Czas(czas),
        };
        let dane = scal(&[
            plik("laptop", vec![kolejnosc(&["Dom"], 300)]),
            plik("telefon", vec![kolejnosc(&["Zdrowie"], 200)]),
        ]);
        assert_eq!(dane.kategorie.lista()[0].nazwa, "Dom");
    }
}
