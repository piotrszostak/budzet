//! Budżet w pamięci: zmiany ze wszystkich plików urządzeń i operacje użytkownika,
//! które zwracają linijki do dopisania we własnym pliku urządzenia.

use crate::data::Data;
use crate::duble::{MozliwyDubel, mozliwe_duble};
use crate::kategorie::{PamiecKategorii, bez_polskich_liter};
use crate::limity::Limity;
use crate::plik_danych::{Czas, WczytanyWyciag, Zmiana};
use crate::scalanie::{Dane, PlikUrzadzenia, ZapisanyWpis, czas_zmiany, scal};
use crate::szybki_wpis::Wpis;
use crate::wczytanie_wyciagu::{
    komentarz_z_notatki, notatka_z_komentarzem, surowa_nazwa, uprosc_nazwe,
};
use crate::zestaw_kategorii::{BladNazwy, Kategorie, OpisKategorii};

/// Zmiana kategorii z tym, co trzeba, żeby ją cofnąć.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZmienioneKategorie {
    /// Wpis, któremu użytkownik zmienił kategorię.
    id: String,
    /// Wpisy, którym zmiana dała inną kategorię, takie jak przed nią.
    poprzednie: Vec<ZapisanyWpis>,
    /// Nazwa wpisu `id` i kategoria, którą pamięć zgadywała dla niej przed zmianą.
    nazwa: String,
    poprzednia_dla_nazwy: String,
}

impl ZmienioneKategorie {
    /// Ile wpisów dostało inną kategorię.
    pub fn liczba(&self) -> usize {
        self.poprzednie.len()
    }

    /// Czy zmiana dała inną kategorię także innym wpisom niż ten wybrany.
    pub fn objela_inne_wpisy(&self) -> bool {
        self.poprzednie
            .iter()
            .any(|zapisany| zapisany.id != self.id)
    }
}

/// Klucz wpisów z banku dla zmiany kategorii: uproszczona nazwa z banku bez wielkich
/// liter i polskich znaków („ŻABKA Z5” i „ZABKA Z999 WARSZAWA” → „zabka”); gdy
/// uproszczenie nic nie zostawia – cała surowa nazwa.
fn klucz_uproszczonej_nazwy(notatka: &str) -> String {
    let surowa = surowa_nazwa(notatka);
    let uproszczona = uprosc_nazwe(surowa);
    if uproszczona.is_empty() {
        return surowa.to_string();
    }
    bez_polskich_liter(&uproszczona.to_lowercase())
}

/// Decyzja z przeglądu dubli z tym, co trzeba, żeby ją cofnąć.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecyzjaDubla {
    /// Oba wpisy sprzed połączenia.
    TenSam {
        reczny: Box<ZapisanyWpis>,
        z_wyciagu: Box<ZapisanyWpis>,
    },
    Rozne(MozliwyDubel),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Budzet {
    /// Nazwa tego urządzenia = nazwa jego pliku (np. „laptop” → laptop.txt).
    urzadzenie: String,
    pliki: Vec<PlikUrzadzenia>,
    dane: Dane,
    /// Ostatni czas nadany przez to urządzenie: kolejne zmiany mają zawsze późniejszy,
    /// nawet gdy zegar się cofnie.
    ostatni_czas: Czas,
}

impl Budzet {
    pub fn nowy(urzadzenie: &str, mut pliki: Vec<PlikUrzadzenia>) -> Self {
        if !pliki.iter().any(|plik| plik.urzadzenie == urzadzenie) {
            pliki.push(PlikUrzadzenia {
                urzadzenie: urzadzenie.to_string(),
                zmiany: Vec::new(),
            });
        }
        let ostatni_czas = pliki
            .iter()
            .filter(|plik| plik.urzadzenie == urzadzenie)
            .flat_map(|plik| plik.zmiany.iter().map(czas_zmiany))
            .max()
            .unwrap_or(Czas(i64::MIN));
        let dane = scal(&pliki);
        Self {
            urzadzenie: urzadzenie.to_string(),
            pliki,
            dane,
            ostatni_czas,
        }
    }

    pub(crate) fn nastepny_czas(&mut self, teraz: Czas) -> Czas {
        self.ostatni_czas = teraz.max(Czas(self.ostatni_czas.0.saturating_add(1)));
        self.ostatni_czas
    }

    pub(crate) fn zastosuj(&mut self, zmiany: Vec<Zmiana>) -> Vec<Zmiana> {
        let wlasny = self
            .pliki
            .iter_mut()
            .find(|plik| plik.urzadzenie == self.urzadzenie)
            .expect("plik tego urządzenia dodany w Budzet::nowy");
        wlasny.zmiany.extend(zmiany.iter().cloned());
        self.dane = scal(&self.pliki);
        zmiany
    }

    /// Podmienia pliki innych urządzeń na wczytane z folderu (np. po synchronizacji).
    /// Własny plik zostaje z pamięci – każda zmiana trafia tam dopiero po zapisie na dysk.
    /// `true`, gdy coś się zmieniło.
    pub fn odswiez(&mut self, z_folderu: Vec<PlikUrzadzenia>) -> bool {
        let wlasny = self
            .pliki
            .iter()
            .find(|plik| plik.urzadzenie == self.urzadzenie)
            .cloned()
            .expect("plik tego urządzenia dodany w Budzet::nowy");
        let mut pliki: Vec<PlikUrzadzenia> = z_folderu
            .into_iter()
            .filter(|plik| plik.urzadzenie != self.urzadzenie)
            .collect();
        pliki.push(wlasny);
        let mut obecne = self.pliki.clone();
        obecne.sort_by(|a, b| a.urzadzenie.cmp(&b.urzadzenie));
        pliki.sort_by(|a, b| a.urzadzenie.cmp(&b.urzadzenie));
        if pliki == obecne {
            return false;
        }
        self.dane = scal(&pliki);
        self.pliki = pliki;
        true
    }

    pub fn urzadzenie(&self) -> &str {
        &self.urzadzenie
    }

    pub fn wpisy(&self) -> &[ZapisanyWpis] {
        &self.dane.wpisy
    }

    pub fn pamiec(&self) -> &PamiecKategorii {
        &self.dane.pamiec
    }

    /// Wczytane wyciągi, każdy raz; wycofany ma `liczba_wpisow` 0.
    pub fn wyciagi(&self) -> &[WczytanyWyciag] {
        &self.dane.wyciagi
    }

    pub fn kategorie(&self) -> &Kategorie {
        &self.dane.kategorie
    }

    /// Nowa kategoria; zwraca zmiany i jej id.
    pub fn dodaj_kategorie(
        &mut self,
        nazwa: &str,
        ikona: &str,
        kolor: &str,
        teraz: Czas,
    ) -> Result<(Vec<Zmiana>, String), BladNazwy> {
        let nazwa = self.dane.kategorie.sprawdz_nazwe(nazwa, None)?;
        let id = self.dane.kategorie.nowe_id(&nazwa);
        let opis = OpisKategorii {
            id: id.clone(),
            nazwa,
            ikona: ikona.to_string(),
            kolor: kolor.to_string(),
        };
        Ok((self.zapisz_opis(opis, teraz), id))
    }

    /// Nowa nazwa, ikona i kolor kategorii; wpisy, limity i poprawki idą za nią same.
    pub fn opisz_kategorie(
        &mut self,
        id: &str,
        nazwa: &str,
        ikona: &str,
        kolor: &str,
        teraz: Czas,
    ) -> Result<Vec<Zmiana>, BladNazwy> {
        let nazwa = self.dane.kategorie.sprawdz_nazwe(nazwa, Some(id))?;
        let opis = OpisKategorii {
            id: id.to_string(),
            nazwa,
            ikona: ikona.to_string(),
            kolor: kolor.to_string(),
        };
        Ok(self.zapisz_opis(opis, teraz))
    }

    fn zapisz_opis(&mut self, opis: OpisKategorii, teraz: Czas) -> Vec<Zmiana> {
        let czas = self.nastepny_czas(teraz);
        self.zastosuj(vec![Zmiana::OpisKategorii { opis, czas }])
    }

    pub fn liczba_wpisow_kategorii(&self, id: &str) -> usize {
        self.dane
            .wpisy
            .iter()
            .filter(|zapisany| zapisany.wpis.kategoria == id)
            .count()
    }

    /// Usuwa kategorię; jej wpisy przechodzą do `cel`, limit znika. Zwraca też opis
    /// do „Cofnij”. `None` dla „Bez kategorii”, usuniętej albo przeniesienia do usuniętej.
    pub fn usun_kategorie(
        &mut self,
        id: &str,
        cel: &str,
        teraz: Czas,
    ) -> Option<(Vec<Zmiana>, OpisKategorii)> {
        let kategorie = &self.dane.kategorie;
        let istnieje = |id: &str| kategorie.lista().iter().any(|opis| opis.id == id);
        if id == crate::kategorie::BEZ_KATEGORII || id == cel || !istnieje(id) || !istnieje(cel) {
            return None;
        }
        let opis = kategorie.opis(id);
        let czas = self.nastepny_czas(teraz);
        let zmiany = self.zastosuj(vec![Zmiana::UsunietaKategoria {
            id: id.to_string(),
            cel: cel.to_string(),
            czas,
        }]);
        Some((zmiany, opis))
    }

    /// „Cofnij” usunięcia: kategoria wraca z wpisami i limitem.
    pub fn przywroc_kategorie(&mut self, opis: &OpisKategorii, teraz: Czas) -> Vec<Zmiana> {
        self.zapisz_opis(opis.clone(), teraz)
    }

    pub fn ustaw_kolejnosc_kategorii(&mut self, ids: Vec<String>, teraz: Czas) -> Vec<Zmiana> {
        let czas = self.nastepny_czas(teraz);
        self.zastosuj(vec![Zmiana::KolejnoscKategorii { ids, czas }])
    }

    pub(crate) fn dane(&self) -> &Dane {
        &self.dane
    }

    pub fn limity_na(&self, rok: i32, miesiac: u32) -> Limity {
        self.dane.limity.na_miesiac(rok, miesiac)
    }

    pub fn czy_bez_limitow(&self) -> bool {
        self.dane.limity.czy_puste()
    }

    /// Nowy wpis; zwraca zmiany do dopisania w pliku.
    pub fn dodaj_wpis(&mut self, wpis: Wpis, teraz: Czas) -> Vec<Zmiana> {
        self.dodaj_wpis_z_notatka(wpis, None, teraz)
    }

    /// Nowy wpis z notatką (komentarz z szybkiego wpisu).
    pub fn dodaj_wpis_z_notatka(
        &mut self,
        wpis: Wpis,
        notatka: Option<String>,
        teraz: Czas,
    ) -> Vec<Zmiana> {
        let czas = self.nastepny_czas(teraz);
        // Czas tego urządzenia nigdy się nie powtarza, więc z nazwą urządzenia daje
        // identyfikator niepowtarzalny we wszystkich plikach.
        let id = format!("{}-{}", w_systemie_36(czas.0), self.urzadzenie);
        self.zastosuj(vec![Zmiana::Wpis {
            id,
            wpis,
            notatka,
            wyciag: None,
            czas,
        }])
    }

    /// Wpis `id` i – gdy jest z wyciągu – inne wpisy z wyciągów z tym samym kluczem
    /// nazwy z banku (`klucz` z notatki), dla których `juz_zmieniony` zwraca fałsz.
    fn wpis_i_te_z_tym_samym_kluczem(
        &self,
        id: &str,
        klucz: impl Fn(&str) -> String,
        juz_zmieniony: impl Fn(&Wpis) -> bool,
    ) -> Vec<ZapisanyWpis> {
        let Some(zapisany) = self.dane.wpisy.iter().find(|zapisany| zapisany.id == id) else {
            return Vec::new();
        };
        let klucz_wpisu = zapisany
            .wyciag
            .as_ref()
            .and(zapisany.notatka.as_deref())
            .map(&klucz);
        let z_tym_samym_kluczem = |inny: &ZapisanyWpis| {
            klucz_wpisu.is_some()
                && inny.wyciag.is_some()
                && inny.notatka.as_deref().map(&klucz) == klucz_wpisu
        };
        self.dane
            .wpisy
            .iter()
            .filter(|inny| {
                inny.id == id || (z_tym_samym_kluczem(inny) && !juz_zmieniony(&inny.wpis))
            })
            .cloned()
            .collect()
    }

    /// Nowa kategoria wpisu `id` i zapamiętanie jej dla nazwy tego wpisu. Wpis
    /// z wyciągu: kategoria także dla innych wpisów z wyciągów o tej samej uproszczonej
    /// nazwie z banku (np. „ZABKA Z1234 K.1 LODZ” i „ZABKA Z999 WARSZAWA” → „Zabka”);
    /// ręczny wpis – tylko on.
    pub fn zmien_kategorie(&mut self, id: &str, kategoria: &str, teraz: Czas) -> Vec<Zmiana> {
        self.zmien_kategorie_z_cofnieciem(id, kategoria, teraz).0
    }

    /// Jak `zmien_kategorie`, do tego wszystko do „Cofnij” (`None` dla nieznanego `id`).
    pub fn zmien_kategorie_z_cofnieciem(
        &mut self,
        id: &str,
        kategoria: &str,
        teraz: Czas,
    ) -> (Vec<Zmiana>, Option<ZmienioneKategorie>) {
        let do_zmiany = self.wpis_i_te_z_tym_samym_kluczem(id, klucz_uproszczonej_nazwy, |wpis| {
            wpis.kategoria == kategoria
        });
        let Some(nazwa) = do_zmiany
            .iter()
            .find(|zapisany| zapisany.id == id)
            .map(|zapisany| zapisany.wpis.nazwa.clone())
        else {
            return (Vec::new(), None);
        };
        let zmienione = ZmienioneKategorie {
            id: id.to_string(),
            poprzednie: do_zmiany
                .iter()
                .filter(|zapisany| zapisany.wpis.kategoria != kategoria)
                .cloned()
                .collect(),
            poprzednia_dla_nazwy: self.dane.pamiec.zgadnij(&nazwa),
            nazwa: nazwa.clone(),
        };
        let czas = self.nastepny_czas(teraz);
        let mut zmiany: Vec<Zmiana> = do_zmiany
            .into_iter()
            .map(|zapisany| Zmiana::Wpis {
                id: zapisany.id,
                wpis: Wpis {
                    kategoria: kategoria.to_string(),
                    ..zapisany.wpis
                },
                notatka: zapisany.notatka,
                wyciag: zapisany.wyciag,
                czas,
            })
            .collect();
        zmiany.push(Zmiana::PoprawkaKategorii {
            nazwa,
            kategoria: kategoria.to_string(),
            czas,
        });
        (self.zastosuj(zmiany), Some(zmienione))
    }

    /// „Cofnij” zmiany kategorii: każdy objęty wpis (o ile jest) wraca do swojej
    /// poprzedniej kategorii – reszta jego późniejszych zmian zostaje – a nazwa do
    /// kategorii, którą przed zmianą zgadywała pamięć.
    pub fn cofnij_zmiane_kategorii(
        &mut self,
        zmienione: &ZmienioneKategorie,
        teraz: Czas,
    ) -> Vec<Zmiana> {
        let czas = self.nastepny_czas(teraz);
        let mut zmiany: Vec<Zmiana> = zmienione
            .poprzednie
            .iter()
            .filter_map(|poprzedni| {
                let teraz = self.dane.wpisy.iter().find(|z| z.id == poprzedni.id)?;
                (teraz.wpis.kategoria != poprzedni.wpis.kategoria).then(|| Zmiana::Wpis {
                    id: teraz.id.clone(),
                    wpis: Wpis {
                        kategoria: poprzedni.wpis.kategoria.clone(),
                        ..teraz.wpis.clone()
                    },
                    notatka: teraz.notatka.clone(),
                    wyciag: teraz.wyciag.clone(),
                    czas,
                })
            })
            .collect();
        zmiany.push(Zmiana::PoprawkaKategorii {
            nazwa: zmienione.nazwa.clone(),
            kategoria: zmienione.poprzednia_dla_nazwy.clone(),
            czas,
        });
        self.zastosuj(zmiany)
    }

    /// Nowa nazwa wpisu `id`. Wpis z wyciągu: nazwa dla wszystkich wpisów z tą samą
    /// nazwą z banku i zapamiętana na kolejne wyciągi; ręczny wpis – tylko on.
    pub fn zmien_nazwe(&mut self, id: &str, nowa: &str, teraz: Czas) -> Vec<Zmiana> {
        let nowa = nowa.trim();
        let Some(zapisany) = self.dane.wpisy.iter().find(|zapisany| zapisany.id == id) else {
            return Vec::new();
        };
        if nowa.is_empty() || zapisany.wpis.nazwa == nowa {
            return Vec::new();
        }
        let surowa = zapisany
            .wyciag
            .as_ref()
            .and(zapisany.notatka.as_deref())
            .map(|notatka| surowa_nazwa(notatka).to_string());
        let do_zmiany = self.wpis_i_te_z_tym_samym_kluczem(
            id,
            |notatka| surowa_nazwa(notatka).to_string(),
            |wpis| wpis.nazwa == nowa,
        );
        let czas = self.nastepny_czas(teraz);
        let mut zmiany: Vec<Zmiana> = do_zmiany
            .into_iter()
            .map(|zapisany| Zmiana::Wpis {
                id: zapisany.id,
                wpis: Wpis {
                    nazwa: nowa.to_string(),
                    ..zapisany.wpis
                },
                notatka: zapisany.notatka,
                wyciag: zapisany.wyciag,
                czas,
            })
            .collect();
        if let Some(surowa) = surowa {
            zmiany.push(Zmiana::NazwaZBanku {
                surowa,
                nazwa: nowa.to_string(),
                czas,
            });
        }
        self.zastosuj(zmiany)
    }

    /// Kategoria dla kilku wpisów naraz – każdy jak przy pojedynczej zmianie (także
    /// poprawka dla nazwy i wpisy z banku o tej samej nazwie); nieznane id pomija.
    pub fn zmien_kategorie_wpisow(
        &mut self,
        ids: &[String],
        kategoria: &str,
        teraz: Czas,
    ) -> Vec<Zmiana> {
        ids.iter()
            .flat_map(|id| self.zmien_kategorie(id, kategoria, teraz))
            .collect()
    }

    /// Zmiana wpisu `id` z okna edycji: kwota, data i komentarz tylko w nim (opis z banku zostaje
    /// pod komentarzem), nazwa jak w `zmien_nazwe`; kategoria bez zmian.
    pub fn edytuj_wpis(
        &mut self,
        id: &str,
        kwota_zl: i64,
        nazwa: &str,
        komentarz: Option<&str>,
        data: Data,
        teraz: Czas,
    ) -> Vec<Zmiana> {
        let Some(zapisany) = self.dane.wpisy.iter().find(|zapisany| zapisany.id == id) else {
            return Vec::new();
        };
        let z_wyciagu = zapisany.wyciag.is_some();
        let notatka = notatka_z_komentarzem(zapisany.notatka.as_deref(), z_wyciagu, komentarz);
        let wpis = Wpis {
            kwota_zl,
            data,
            ..zapisany.wpis.clone()
        };
        let mut zmiany = Vec::new();
        if wpis != zapisany.wpis || notatka != zapisany.notatka {
            let wyciag = zapisany.wyciag.clone();
            let czas = self.nastepny_czas(teraz);
            zmiany = self.zastosuj(vec![Zmiana::Wpis {
                id: id.to_string(),
                wpis,
                notatka,
                wyciag,
                czas,
            }]);
        }
        zmiany.extend(self.zmien_nazwe(id, nazwa, teraz));
        zmiany
    }

    pub fn zapamietaj_kategorie(
        &mut self,
        nazwa: &str,
        kategoria: &str,
        teraz: Czas,
    ) -> Vec<Zmiana> {
        let czas = self.nastepny_czas(teraz);
        self.zastosuj(vec![Zmiana::PoprawkaKategorii {
            nazwa: nazwa.to_string(),
            kategoria: kategoria.to_string(),
            czas,
        }])
    }

    /// Limit od miesiąca `rok`-`miesiac` w górę; 0 = bez limitu.
    pub fn ustaw_limit(
        &mut self,
        rok: i32,
        miesiac: u32,
        kategoria: &str,
        kwota_zl: i64,
        teraz: Czas,
    ) -> Vec<Zmiana> {
        let czas = self.nastepny_czas(teraz);
        self.zastosuj(vec![Zmiana::Limit {
            rok,
            miesiac,
            kategoria: kategoria.to_string(),
            kwota_zl: kwota_zl.max(0),
            czas,
        }])
    }

    /// „Ten sam”: zostaje wpis z wyciągu z kwotą i datą z banku, a nazwą, kategorią i komentarzem
    /// z ręcznego wpisu (bez komentarza – zostaje komentarz wpisu z banku); ręczny znika.
    /// `None`, gdy któregoś wpisu już nie ma.
    pub fn ten_sam(
        &mut self,
        para: &MozliwyDubel,
        teraz: Czas,
    ) -> Option<(Vec<Zmiana>, DecyzjaDubla)> {
        let znajdz = |id: &str| {
            self.dane
                .wpisy
                .iter()
                .find(|zapisany| zapisany.id == id)
                .cloned()
        };
        let reczny = znajdz(&para.reczny)?;
        let z_wyciagu = znajdz(&para.z_wyciagu)?;
        let komentarz = reczny
            .notatka
            .as_deref()
            .or_else(|| komentarz_z_notatki(z_wyciagu.notatka.as_deref()?, true));
        let polaczony = Zmiana::Wpis {
            id: z_wyciagu.id.clone(),
            wpis: Wpis {
                nazwa: reczny.wpis.nazwa.clone(),
                kategoria: reczny.wpis.kategoria.clone(),
                ..z_wyciagu.wpis.clone()
            },
            notatka: notatka_z_komentarzem(z_wyciagu.notatka.as_deref(), true, komentarz),
            wyciag: z_wyciagu.wyciag.clone(),
            czas: self.nastepny_czas(teraz),
        };
        let usuniecie = Zmiana::Usuniecie {
            id: reczny.id.clone(),
            czas: self.nastepny_czas(teraz),
        };
        let zmiany = self.zastosuj(vec![polaczony, usuniecie]);
        Some((
            zmiany,
            DecyzjaDubla::TenSam {
                reczny: Box::new(reczny),
                z_wyciagu: Box::new(z_wyciagu),
            },
        ))
    }

    /// Usuwa wpis; zwraca zmiany i usunięty wpis do „Cofnij”.
    pub fn usun_wpis(&mut self, id: &str, teraz: Czas) -> Option<(Vec<Zmiana>, ZapisanyWpis)> {
        let (zmiany, mut usuniete) = self.usun_wpisy(&[id.to_string()], teraz);
        Some((zmiany, usuniete.pop()?))
    }

    /// Usuwa wpisy (nieznane id pomija); zwraca zmiany i usunięte wpisy do „Cofnij”.
    pub fn usun_wpisy(&mut self, ids: &[String], teraz: Czas) -> (Vec<Zmiana>, Vec<ZapisanyWpis>) {
        let usuniete: Vec<ZapisanyWpis> = self
            .dane
            .wpisy
            .iter()
            .filter(|zapisany| ids.contains(&zapisany.id))
            .cloned()
            .collect();
        if usuniete.is_empty() {
            return (Vec::new(), usuniete);
        }
        let czas = self.nastepny_czas(teraz);
        let zmiany = usuniete
            .iter()
            .map(|zapisany| Zmiana::Usuniecie {
                id: zapisany.id.clone(),
                czas,
            })
            .collect();
        (self.zastosuj(zmiany), usuniete)
    }

    /// „Cofnij” po usunięciu: wpisy wracają takie, jakie były, na swoje miejsca na liście.
    pub fn przywroc_wpisy(&mut self, usuniete: &[ZapisanyWpis], teraz: Czas) -> Vec<Zmiana> {
        if usuniete.is_empty() {
            return Vec::new();
        }
        let czas = self.nastepny_czas(teraz);
        let zmiany = usuniete
            .iter()
            .map(|zapisany| Zmiana::Wpis {
                id: zapisany.id.clone(),
                wpis: zapisany.wpis.clone(),
                notatka: zapisany.notatka.clone(),
                wyciag: zapisany.wyciag.clone(),
                czas,
            })
            .collect();
        self.zastosuj(zmiany)
    }

    /// Para do „Ten sam” z zaznaczenia: dokładnie dwa wpisy, jeden ręczny i jeden z wyciągu.
    pub fn para_z_zaznaczonych(&self, ids: &[String]) -> Option<MozliwyDubel> {
        let [a, b] = ids else {
            return None;
        };
        let z_wyciagu = |id: &str| {
            self.dane
                .wpisy
                .iter()
                .find(|zapisany| zapisany.id == id)
                .map(|zapisany| zapisany.wyciag.is_some())
        };
        let para = |reczny: &String, z_wyciagu: &String| MozliwyDubel {
            reczny: reczny.clone(),
            z_wyciagu: z_wyciagu.clone(),
        };
        match (z_wyciagu(a)?, z_wyciagu(b)?) {
            (false, true) => Some(para(a, b)),
            (true, false) => Some(para(b, a)),
            _ => None,
        }
    }

    /// „Różne” z decyzją do cofnięcia.
    pub fn rozne(&mut self, para: &MozliwyDubel, teraz: Czas) -> (Vec<Zmiana>, DecyzjaDubla) {
        (
            self.oznacz_rozne(para, teraz),
            DecyzjaDubla::Rozne(para.clone()),
        )
    }

    /// Cofnięcie decyzji: „Ten sam” przywraca oba wpisy, „Różne” – parę do przejrzenia.
    pub fn cofnij_decyzje(&mut self, decyzja: &DecyzjaDubla, teraz: Czas) -> Vec<Zmiana> {
        match decyzja {
            DecyzjaDubla::Rozne(para) => self.cofnij_rozne(para, teraz),
            DecyzjaDubla::TenSam { reczny, z_wyciagu } => {
                let zmiany = [z_wyciagu, reczny]
                    .into_iter()
                    .map(|zapisany| Zmiana::Wpis {
                        id: zapisany.id.clone(),
                        wpis: zapisany.wpis.clone(),
                        notatka: zapisany.notatka.clone(),
                        wyciag: zapisany.wyciag.clone(),
                        czas: self.nastepny_czas(teraz),
                    })
                    .collect();
                self.zastosuj(zmiany)
            }
        }
    }

    /// Pary do przejrzenia: ręczny wydatek i wydatek z wyciągu, bez oznaczonych „Różne”.
    pub fn mozliwe_duble(&self) -> Vec<MozliwyDubel> {
        mozliwe_duble(&self.dane.wpisy, &self.dane.rozne)
    }

    /// „Różne”: para nie wraca, także na innych urządzeniach.
    pub fn oznacz_rozne(&mut self, para: &MozliwyDubel, teraz: Czas) -> Vec<Zmiana> {
        self.zapisz_rozne(para, false, teraz)
    }

    /// Cofnięcie „Różne”: para wraca do przejrzenia.
    pub fn cofnij_rozne(&mut self, para: &MozliwyDubel, teraz: Czas) -> Vec<Zmiana> {
        self.zapisz_rozne(para, true, teraz)
    }

    fn zapisz_rozne(&mut self, para: &MozliwyDubel, cofniete: bool, teraz: Czas) -> Vec<Zmiana> {
        let czas = self.nastepny_czas(teraz);
        self.zastosuj(vec![Zmiana::Rozne {
            reczny: para.reczny.clone(),
            z_wyciagu: para.z_wyciagu.clone(),
            cofniete,
            czas,
        }])
    }
}

fn w_systemie_36(liczba: i64) -> String {
    const CYFRY: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut reszta = liczba.unsigned_abs();
    let mut cyfry = Vec::new();
    loop {
        cyfry.push(CYFRY[(reszta % 36) as usize]);
        reszta /= 36;
        if reszta == 0 {
            break;
        }
    }
    if liczba < 0 {
        cyfry.push(b'_');
    }
    cyfry.reverse();
    String::from_utf8(cyfry).expect("same cyfry ASCII")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wpis(kwota_zl: i64, nazwa: &str, kategoria: &str) -> Wpis {
        Wpis {
            kwota_zl,
            nazwa: nazwa.into(),
            kategoria: kategoria.into(),
            data: Data::new(2026, 11, 28),
        }
    }

    fn nazwy(budzet: &Budzet) -> Vec<(&str, &str)> {
        budzet
            .wpisy()
            .iter()
            .map(|z| (z.wpis.nazwa.as_str(), z.wpis.kategoria.as_str()))
            .collect()
    }

    #[test]
    fn komentarz_nowego_wpisu_trafia_do_notatki_i_pliku() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        let zmiany = budzet.dodaj_wpis_z_notatka(
            wpis(-39, "biedronka", "Jedzenie"),
            Some("zakupy na weekend".into()),
            Czas(1000),
        );
        assert_eq!(
            budzet.wpisy()[0].notatka.as_deref(),
            Some("zakupy na weekend")
        );
        assert!(matches!(
            &zmiany[0],
            Zmiana::Wpis { notatka: Some(notatka), wyciag: None, .. } if notatka == "zakupy na weekend"
        ));
    }

    #[test]
    fn dodany_wpis_widac_od_razu_i_w_zmianach_do_pliku() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        let zmiany = budzet.dodaj_wpis(wpis(-39, "biedra", "Jedzenie"), Czas(1000));
        assert_eq!(nazwy(&budzet), vec![("biedra", "Jedzenie")]);
        assert_eq!(zmiany.len(), 1);
        let Zmiana::Wpis {
            id,
            wpis: zapisany,
            czas,
            ..
        } = &zmiany[0]
        else {
            panic!("{zmiany:?}");
        };
        assert_eq!(zapisany.nazwa, "biedra");
        assert_eq!(*czas, Czas(1000));
        assert_eq!(budzet.wpisy()[0].id, *id);
    }

    #[test]
    fn identyfikatory_sa_rozne_takze_miedzy_urzadzeniami() {
        let mut laptop = Budzet::nowy("laptop", vec![]);
        let mut telefon = Budzet::nowy("telefon", vec![]);
        let a = laptop.dodaj_wpis(wpis(-1, "a", "Jedzenie"), Czas(1000));
        let b = laptop.dodaj_wpis(wpis(-2, "b", "Jedzenie"), Czas(1000));
        let c = telefon.dodaj_wpis(wpis(-3, "c", "Jedzenie"), Czas(1000));
        let id = |zmiany: &[Zmiana]| match &zmiany[0] {
            Zmiana::Wpis { id, .. } => id.clone(),
            inna => panic!("{inna:?}"),
        };
        let (a, b, c) = (id(&a), id(&b), id(&c));
        assert_ne!(a, b);
        assert_ne!(a, c);
        assert_ne!(b, c);
        for id in [a, b, c] {
            assert!(!id.contains([' ', '"']), "{id}");
        }
    }

    #[test]
    fn czas_zmian_rosnie_nawet_gdy_zegar_sie_cofnie() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        budzet.dodaj_wpis(wpis(-39, "biedra", "Jedzenie"), Czas(5000));
        let zmiany = budzet.ustaw_limit(2026, 11, "Jedzenie", 900, Czas(4000));
        let Zmiana::Limit { czas, .. } = zmiany[0] else {
            panic!("{zmiany:?}");
        };
        assert_eq!(czas, Czas(5001));
    }

    #[test]
    fn zmiana_kategorii_poprawia_wpis_i_zapamietuje_nazwe() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        budzet.dodaj_wpis(wpis(-12, "u Zdzicha", "Bez kategorii"), Czas(1000));
        let id = budzet.wpisy()[0].id.clone();
        let zmiany = budzet.zmien_kategorie(&id, "Kawiarnie", Czas(2000));
        assert_eq!(nazwy(&budzet), vec![("u Zdzicha", "Kawiarnie")]);
        assert_eq!(budzet.pamiec().zgadnij("U ZDZICHA"), "Kawiarnie");
        assert_eq!(zmiany.len(), 2);
        assert!(matches!(&zmiany[0], Zmiana::Wpis { id: zmieniony, .. } if *zmieniony == id));
        assert!(
            matches!(&zmiany[1], Zmiana::PoprawkaKategorii { kategoria, .. } if kategoria == "Kawiarnie")
        );
    }

    #[test]
    fn zmiana_kategorii_przenosi_notatke_i_znacznik_wyciagu() {
        let z_wyciagu = PlikUrzadzenia {
            urzadzenie: "telefon".into(),
            zmiany: vec![Zmiana::Wpis {
                id: "w1".into(),
                wpis: wpis(-40, "Żabka", "Bez kategorii"),
                notatka: Some("ŻABKA Z1234 39,99 PLN".into()),
                wyciag: Some("ing-1".into()),
                czas: Czas(500),
            }],
        };
        let mut budzet = Budzet::nowy("laptop", vec![z_wyciagu]);
        let zmiany = budzet.zmien_kategorie("w1", "Jedzenie", Czas(1000));
        assert!(matches!(
            &zmiany[0],
            Zmiana::Wpis { notatka: Some(notatka), wyciag: Some(wyciag), .. }
                if notatka == "ŻABKA Z1234 39,99 PLN" && wyciag == "ing-1"
        ));
        assert_eq!(budzet.wpisy()[0].wyciag.as_deref(), Some("ing-1"));
    }

    fn z_wyciagu(id: &str, nazwa: &str, notatka: &str, czas: i64) -> Zmiana {
        Zmiana::Wpis {
            id: id.into(),
            wpis: wpis(-40, nazwa, "Jedzenie"),
            notatka: Some(notatka.into()),
            wyciag: Some("ing-1".into()),
            czas: Czas(czas),
        }
    }

    #[test]
    fn nowa_nazwa_wpisu_z_wyciagu_dla_wszystkich_z_ta_nazwa_z_banku_i_zapamietana() {
        let telefon = PlikUrzadzenia {
            urzadzenie: "telefon".into(),
            zmiany: vec![
                z_wyciagu(
                    "w1",
                    "Lidl Testowa Zmyslonowo",
                    "LIDL TESTOWA ZMYSLONOWO · Płatność kartą · −42,37 zł",
                    1,
                ),
                z_wyciagu(
                    "w2",
                    "Lidl Testowa Zmyslonowo",
                    "LIDL TESTOWA ZMYSLONOWO · Płatność kartą · −9,10 zł",
                    2,
                ),
                z_wyciagu("w3", "Zabka", "ZABKA Z1 · Płatność kartą · −5,00 zł", 3),
                Zmiana::Wpis {
                    id: "r1".into(),
                    wpis: wpis(-12, "Lidl Testowa Zmyslonowo", "Jedzenie"),
                    notatka: None,
                    wyciag: None,
                    czas: Czas(4),
                },
            ],
        };
        let mut budzet = Budzet::nowy("laptop", vec![telefon]);
        let zmiany = budzet.zmien_nazwe("w2", "  Lidl ", Czas(1000));
        assert_eq!(
            nazwy(&budzet)
                .iter()
                .map(|(nazwa, _)| *nazwa)
                .collect::<Vec<_>>(),
            ["Lidl", "Lidl", "Zabka", "Lidl Testowa Zmyslonowo"]
        );
        assert!(zmiany.iter().any(|zmiana| matches!(
            zmiana,
            Zmiana::NazwaZBanku { surowa, nazwa, .. } if surowa == "LIDL TESTOWA ZMYSLONOWO" && nazwa == "Lidl"
        )));
        // Notatka, znacznik wyciągu i kategoria zostają.
        let w1 = &budzet.wpisy()[0];
        assert_eq!(
            w1.notatka.as_deref(),
            Some("LIDL TESTOWA ZMYSLONOWO · Płatność kartą · −42,37 zł")
        );
        assert_eq!(w1.wyciag.as_deref(), Some("ing-1"));
        assert_eq!(w1.wpis.kategoria, "Jedzenie");
        assert_eq!(zmiany.len(), 3, "dwa wpisy i jedna nazwa z banku");
    }

    #[test]
    fn nowa_kategoria_wpisu_z_wyciagu_dla_wszystkich_z_ta_nazwa_z_banku_i_zapamietana() {
        let juz_w_dom = Zmiana::Wpis {
            id: "w3".into(),
            wpis: wpis(-40, "Lidl", "Dom"),
            notatka: Some("LIDL TESTOWA ZMYSLONOWO · Płatność kartą · −1,00 zł".into()),
            wyciag: Some("ing-2".into()),
            czas: Czas(3),
        };
        let telefon = PlikUrzadzenia {
            urzadzenie: "telefon".into(),
            zmiany: vec![
                z_wyciagu(
                    "w1",
                    "Lidl",
                    "LIDL TESTOWA ZMYSLONOWO · Płatność kartą · −42,37 zł",
                    1,
                ),
                z_wyciagu(
                    "w2",
                    "Lidl",
                    "LIDL TESTOWA ZMYSLONOWO · Płatność kartą · −9,10 zł",
                    2,
                ),
                juz_w_dom,
                z_wyciagu("w4", "Zabka", "ZABKA Z1 · Płatność kartą · −5,00 zł", 4),
                Zmiana::Wpis {
                    id: "r1".into(),
                    wpis: wpis(-12, "Lidl", "Jedzenie"),
                    notatka: None,
                    wyciag: None,
                    czas: Czas(5),
                },
            ],
        };
        let mut budzet = Budzet::nowy("laptop", vec![telefon]);
        let zmiany = budzet.zmien_kategorie("w2", "Dom", Czas(1000));
        let kategorie: Vec<&str> = nazwy(&budzet)
            .iter()
            .map(|(_, kategoria)| *kategoria)
            .collect();
        assert_eq!(kategorie, ["Dom", "Dom", "Dom", "Jedzenie", "Jedzenie"]);
        let zmienione: Vec<&str> = zmiany
            .iter()
            .filter_map(|zmiana| match zmiana {
                Zmiana::Wpis { id, .. } => Some(id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(zmienione, ["w1", "w2"], "w3 już ma tę kategorię");
        assert!(zmiany.iter().any(|zmiana| matches!(
            zmiana,
            Zmiana::PoprawkaKategorii { nazwa, kategoria, .. } if nazwa == "Lidl" && kategoria == "Dom"
        )));
        // Notatka i znacznik wyciągu zostają.
        let w1 = &budzet.wpisy()[0];
        assert_eq!(w1.wyciag.as_deref(), Some("ing-1"));
        assert_eq!(
            w1.notatka.as_deref(),
            Some("LIDL TESTOWA ZMYSLONOWO · Płatność kartą · −42,37 zł")
        );
    }

    #[test]
    fn zbiorcza_kategoria_zmienia_zaznaczone_jak_pojedyncza_i_pomija_nieznane() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        budzet.dodaj_wpis(wpis(-39, "biedra", "Jedzenie"), Czas(1000));
        budzet.dodaj_wpis(wpis(-12, "kawa", "Kawiarnie"), Czas(1001));
        budzet.dodaj_wpis(wpis(-50, "paliwo", "Transport"), Czas(1002));
        let ids: Vec<String> = budzet.wpisy().iter().map(|z| z.id.clone()).collect();
        let zaznaczone = vec![ids[0].clone(), ids[1].clone(), "brak".to_string()];
        let zmiany = budzet.zmien_kategorie_wpisow(&zaznaczone, "Dom", Czas(2000));
        assert_eq!(
            nazwy(&budzet),
            vec![("biedra", "Dom"), ("kawa", "Dom"), ("paliwo", "Transport")]
        );
        assert_eq!(zmiany.len(), 4, "dwa wpisy i dwie poprawki dla nazw");
        assert_eq!(budzet.pamiec().zgadnij("kawa"), "Dom");
    }

    #[test]
    fn nowa_kategoria_recznego_wpisu_tylko_dla_niego() {
        let mut budzet = Budzet::nowy(
            "laptop",
            vec![
                plik("telefon", "r1", "biedra", 1),
                plik("tablet", "r2", "biedra", 2),
            ],
        );
        let zmiany = budzet.zmien_kategorie("r1", "Dom", Czas(1000));
        assert_eq!(zmiany.len(), 2, "wpis i poprawka dla nazwy");
        let zmieniony = budzet.wpisy().iter().find(|z| z.id == "r1").unwrap();
        let drugi = budzet.wpisy().iter().find(|z| z.id == "r2").unwrap();
        assert_eq!(zmieniony.wpis.kategoria, "Dom");
        assert_ne!(drugi.wpis.kategoria, "Dom");
    }

    #[test]
    fn nowa_nazwa_recznego_wpisu_tylko_dla_niego() {
        let mut budzet = Budzet::nowy(
            "laptop",
            vec![
                plik("telefon", "r1", "biedra", 1),
                plik("tablet", "r2", "biedra", 2),
            ],
        );
        let zmiany = budzet.zmien_nazwe("r1", "Biedronka", Czas(1000));
        assert_eq!(zmiany.len(), 1);
        let mut nazwy_wpisow: Vec<&str> = nazwy(&budzet).iter().map(|(nazwa, _)| *nazwa).collect();
        nazwy_wpisow.sort();
        assert_eq!(nazwy_wpisow, ["Biedronka", "biedra"]);
    }

    #[test]
    fn pusta_albo_ta_sama_nazwa_niczego_nie_zmienia() {
        let mut budzet = Budzet::nowy("laptop", vec![plik("telefon", "r1", "biedra", 1)]);
        assert!(budzet.zmien_nazwe("r1", "   ", Czas(1000)).is_empty());
        assert!(budzet.zmien_nazwe("r1", "biedra", Czas(1000)).is_empty());
        assert!(budzet.zmien_nazwe("brak", "Lidl", Czas(1000)).is_empty());
    }

    #[test]
    fn zmiana_kategorii_nieznanego_wpisu_nic_nie_robi() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        assert!(budzet.zmien_kategorie("brak", "Dom", Czas(1)).is_empty());
    }

    /// Dwie Żabki z różnymi surowymi nazwami (jedna wcześniej ręcznie w „Kawiarnie”),
    /// Żabka z innym znakiem „Ż”, Lidl i ręczny wpis „Zabka”.
    fn budzet_z_zabkami() -> Budzet {
        let mut kawiarnie = z_wyciagu(
            "w2",
            "Zabka",
            "ZABKA Z999 WARSZAWA · Płatność kartą · −8,00 zł",
            2,
        );
        if let Zmiana::Wpis { wpis, .. } = &mut kawiarnie {
            wpis.kategoria = "Kawiarnie".into();
        }
        let telefon = PlikUrzadzenia {
            urzadzenie: "telefon".into(),
            zmiany: vec![
                z_wyciagu(
                    "w1",
                    "Zabka",
                    "ZABKA Z1234 K.1 LODZ · Płatność kartą · −5,00 zł",
                    1,
                ),
                kawiarnie,
                z_wyciagu("w3", "Żabka", "ŻABKA Z5 · Płatność kartą · −3,00 zł", 3),
                z_wyciagu("w4", "Lidl", "LIDL Z1 · Płatność kartą · −9,00 zł", 4),
                Zmiana::Wpis {
                    id: "r1".into(),
                    wpis: wpis(-12, "Zabka", "Jedzenie"),
                    notatka: None,
                    wyciag: None,
                    czas: Czas(5),
                },
            ],
        };
        Budzet::nowy("laptop", vec![telefon])
    }

    fn kategorie(budzet: &Budzet) -> Vec<&str> {
        nazwy(budzet)
            .iter()
            .map(|(_, kategoria)| *kategoria)
            .collect()
    }

    #[test]
    fn kategoria_wpisu_z_banku_dla_wszystkich_o_tej_samej_uproszczonej_nazwie() {
        let mut budzet = budzet_z_zabkami();
        let (_, zmienione) = budzet.zmien_kategorie_z_cofnieciem("w1", "Dom", Czas(1000));
        assert_eq!(
            kategorie(&budzet),
            ["Dom", "Dom", "Dom", "Jedzenie", "Jedzenie"],
            "Żabki z banku (także ręcznie ustawiona w Kawiarnie) – tak; Lidl i ręczna Zabka – nie"
        );
        let zmienione = zmienione.expect("wpis istnieje");
        assert_eq!(zmienione.liczba(), 3);
        assert!(zmienione.objela_inne_wpisy());
    }

    #[test]
    fn kategoria_recznego_wpisu_bez_innych_do_cofniecia() {
        let mut budzet = budzet_z_zabkami();
        let (_, zmienione) = budzet.zmien_kategorie_z_cofnieciem("r1", "Dom", Czas(1000));
        assert_eq!(
            kategorie(&budzet),
            ["Jedzenie", "Kawiarnie", "Jedzenie", "Jedzenie", "Dom"]
        );
        let zmienione = zmienione.expect("wpis istnieje");
        assert_eq!(zmienione.liczba(), 1);
        assert!(!zmienione.objela_inne_wpisy());
    }

    #[test]
    fn do_cofniecia_tylko_wpisy_z_inna_kategoria() {
        let mut budzet = budzet_z_zabkami();
        let (_, zmienione) = budzet.zmien_kategorie_z_cofnieciem("w2", "Jedzenie", Czas(1000));
        let zmienione = zmienione.expect("wpis istnieje");
        assert_eq!(zmienione.liczba(), 1, "w1 i w3 już były w Jedzenie");
        assert!(!zmienione.objela_inne_wpisy());
    }

    #[test]
    fn cofniecie_zmiany_kategorii_przywraca_kazdemu_poprzednia_i_zgadywanie_nazwy() {
        let mut budzet = budzet_z_zabkami();
        let przed = budzet.pamiec().zgadnij("Zabka");
        let (_, zmienione) = budzet.zmien_kategorie_z_cofnieciem("w1", "Dom", Czas(1000));
        assert_eq!(budzet.pamiec().zgadnij("Zabka"), "Dom");
        let zmiany = budzet.cofnij_zmiane_kategorii(&zmienione.unwrap(), Czas(2000));
        assert_eq!(
            kategorie(&budzet),
            ["Jedzenie", "Kawiarnie", "Jedzenie", "Jedzenie", "Jedzenie"]
        );
        assert_eq!(budzet.pamiec().zgadnij("Zabka"), przed);
        // Notatka i znacznik wyciągu zostają.
        assert!(zmiany.iter().all(|zmiana| match zmiana {
            Zmiana::Wpis {
                wyciag, notatka, ..
            } => wyciag.is_some() && notatka.is_some(),
            _ => true,
        }));
    }

    #[test]
    fn cofniecie_pomija_usuniety_wpis_i_zostawia_inne_zmiany() {
        let mut budzet = budzet_z_zabkami();
        let (_, zmienione) = budzet.zmien_kategorie_z_cofnieciem("w1", "Dom", Czas(1000));
        budzet.usun_wpis("w3", Czas(1500));
        budzet.zmien_nazwe("w2", "Żabka pod domem", Czas(1600));
        budzet.cofnij_zmiane_kategorii(&zmienione.unwrap(), Czas(2000));
        assert_eq!(
            nazwy(&budzet),
            vec![
                ("Zabka", "Jedzenie"),
                ("Żabka pod domem", "Kawiarnie"),
                ("Lidl", "Jedzenie"),
                ("Zabka", "Jedzenie"),
            ]
        );
    }

    // --- usuwanie ---

    #[test]
    fn usuniety_wpis_znika_a_zmiana_trafia_do_pliku() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        budzet.dodaj_wpis(wpis(-39, "biedra", "Jedzenie"), Czas(1000));
        budzet.dodaj_wpis(wpis(-12, "kawa", "Kawiarnie"), Czas(1001));
        let id = budzet.wpisy()[0].id.clone();
        let (zmiany, usuniety) = budzet.usun_wpis(&id, Czas(2000)).expect("wpis istnieje");
        assert_eq!(nazwy(&budzet), vec![("kawa", "Kawiarnie")]);
        assert_eq!(usuniety.wpis.nazwa, "biedra");
        assert_eq!(
            zmiany,
            vec![Zmiana::Usuniecie {
                id,
                czas: Czas(2000)
            }]
        );
    }

    #[test]
    fn zbiorcze_usuniecie_i_cofniecie_przywraca_wszystkie_na_swoje_miejsca() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        budzet.dodaj_wpis(wpis(-39, "biedra", "Jedzenie"), Czas(1000));
        budzet.dodaj_wpis(wpis(-12, "kawa", "Kawiarnie"), Czas(1001));
        budzet.dodaj_wpis(wpis(-50, "paliwo", "Transport"), Czas(1002));
        let przed = budzet.wpisy().to_vec();
        let ids = vec![przed[0].id.clone(), przed[2].id.clone(), "brak".to_string()];
        let (zmiany, usuniete) = budzet.usun_wpisy(&ids, Czas(2000));
        assert_eq!(nazwy(&budzet), vec![("kawa", "Kawiarnie")]);
        assert_eq!(zmiany.len(), 2);
        assert_eq!(usuniete, vec![przed[0].clone(), przed[2].clone()]);
        budzet.przywroc_wpisy(&usuniete, Czas(2001));
        assert_eq!(budzet.wpisy(), &przed[..]);
    }

    #[test]
    fn zbiorcze_usuniecie_bez_znanych_wpisow_nic_nie_zapisuje() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        let (zmiany, usuniete) = budzet.usun_wpisy(&["brak".to_string()], Czas(1));
        assert!(zmiany.is_empty() && usuniete.is_empty());
    }

    #[test]
    fn usuniecie_nieznanego_wpisu_nic_nie_robi() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        assert!(budzet.usun_wpis("brak", Czas(1)).is_none());
    }

    #[test]
    fn cofniecie_usuniecia_przywraca_wpis_z_notatka_i_znacznikiem_na_tym_samym_miejscu() {
        let mut budzet = Budzet::nowy(
            "laptop",
            vec![PlikUrzadzenia {
                urzadzenie: "telefon".into(),
                zmiany: vec![
                    z_wyciagu("w1", "Zabka", "ZABKA Z1 39,99 PLN", 100),
                    z_wyciagu("w2", "Orlen", "ORLEN 200,00 PLN", 101),
                ],
            }],
        );
        let (_, usuniety) = budzet.usun_wpis("w1", Czas(2000)).expect("wpis istnieje");
        let zmiany = budzet.przywroc_wpisy(std::slice::from_ref(&usuniety), Czas(2001));
        assert_eq!(zmiany.len(), 1);
        assert_eq!(budzet.wpisy()[0], usuniety);
        assert_eq!(
            nazwy(&budzet),
            vec![("Zabka", "Jedzenie"), ("Orlen", "Jedzenie")]
        );
    }

    #[test]
    fn zmiany_z_wczytanych_plikow_i_wlasne_skladaja_sie_razem() {
        let z_telefonu = PlikUrzadzenia {
            urzadzenie: "telefon".into(),
            zmiany: vec![Zmiana::Wpis {
                id: "t1".into(),
                wpis: wpis(-2000, "czynsz", "Dom"),
                notatka: None,
                wyciag: None,
                czas: Czas(500),
            }],
        };
        let mut budzet = Budzet::nowy("laptop", vec![z_telefonu]);
        budzet.dodaj_wpis(wpis(-39, "biedra", "Jedzenie"), Czas(1000));
        assert_eq!(
            nazwy(&budzet),
            vec![("czynsz", "Dom"), ("biedra", "Jedzenie")]
        );
        // Własny czas startuje za najpóźniejszą zmianą tego urządzenia z pliku.
        let z_laptopa = PlikUrzadzenia {
            urzadzenie: "laptop".into(),
            zmiany: vec![Zmiana::Usuniecie {
                id: "x".into(),
                czas: Czas(9000),
            }],
        };
        let mut wczytany = Budzet::nowy("laptop", vec![z_laptopa]);
        let zmiany = wczytany.ustaw_limit(2026, 11, "Dom", 1500, Czas(100));
        assert!(matches!(
            zmiany[0],
            Zmiana::Limit {
                czas: Czas(9001),
                ..
            }
        ));
    }

    const OPIS_ZABKI: &str = "ZABKA Z1 · Płatność kartą · −39,99 zł";

    fn po_id<'a>(budzet: &'a Budzet, id: &str) -> &'a ZapisanyWpis {
        budzet.wpisy().iter().find(|z| z.id == id).unwrap()
    }

    #[test]
    fn edycja_wpisu_z_wyciagu_kwota_data_komentarz_tylko_jego_nazwa_dla_wszystkich() {
        let plik = PlikUrzadzenia {
            urzadzenie: "telefon".into(),
            zmiany: vec![
                z_wyciagu("w1", "Żabka", OPIS_ZABKI, 1),
                z_wyciagu("w2", "Żabka", OPIS_ZABKI, 2),
            ],
        };
        let mut budzet = Budzet::nowy("laptop", vec![plik]);
        let zmiany = budzet.edytuj_wpis(
            "w1",
            -45,
            "Żabka nocna",
            Some("na weekend"),
            Data::new(2026, 11, 12),
            Czas(1000),
        );
        assert!(!zmiany.is_empty());
        let w1 = po_id(&budzet, "w1");
        assert_eq!(w1.wpis.kwota_zl, -45);
        assert_eq!(w1.wpis.nazwa, "Żabka nocna");
        assert_eq!(w1.wpis.kategoria, "Jedzenie");
        assert_eq!(w1.wpis.data, Data::new(2026, 11, 12));
        assert_eq!(
            w1.notatka.as_deref(),
            Some("na weekend\nZABKA Z1 · Płatność kartą · −39,99 zł")
        );
        assert_eq!(w1.wyciag.as_deref(), Some("ing-1"));
        let w2 = po_id(&budzet, "w2");
        assert_eq!(w2.wpis.nazwa, "Żabka nocna");
        assert_eq!(w2.wpis.kwota_zl, -40);
        assert_eq!(w2.notatka.as_deref(), Some(OPIS_ZABKI));
    }

    #[test]
    fn edycja_recznego_wpisu_usuwa_pusty_komentarz_i_zostawia_kategorie() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        budzet.dodaj_wpis_z_notatka(
            wpis(-12, "kawa", "Kawiarnie"),
            Some("z Olą".into()),
            Czas(1),
        );
        let id = budzet.wpisy()[0].id.clone();
        budzet.edytuj_wpis(
            &id,
            15,
            "kawa i ciastko",
            None,
            Data::new(2026, 11, 28),
            Czas(2),
        );
        let zapisany = &budzet.wpisy()[0];
        assert_eq!(zapisany.wpis.kwota_zl, 15);
        assert_eq!(zapisany.wpis.nazwa, "kawa i ciastko");
        assert_eq!(zapisany.wpis.kategoria, "Kawiarnie");
        assert_eq!(zapisany.notatka, None);
    }

    #[test]
    fn edycja_bez_zmian_niczego_nie_zapisuje() {
        let plik = PlikUrzadzenia {
            urzadzenie: "telefon".into(),
            zmiany: vec![z_wyciagu("w1", "Żabka", OPIS_ZABKI, 1)],
        };
        let mut budzet = Budzet::nowy("laptop", vec![plik]);
        let zmiany = budzet.edytuj_wpis("w1", -40, "Żabka", None, Data::new(2026, 11, 28), Czas(9));
        assert!(zmiany.is_empty());
        assert!(
            budzet
                .edytuj_wpis("brak", -1, "x", None, Data::new(2026, 11, 28), Czas(9))
                .is_empty()
        );
    }

    #[test]
    fn limity_na_miesiac_po_ustawieniu() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        assert!(budzet.czy_bez_limitow());
        budzet.ustaw_limit(2026, 11, "Jedzenie", 1000, Czas(1));
        budzet.ustaw_limit(2026, 12, "Jedzenie", 0, Czas(2));
        assert!(!budzet.czy_bez_limitow());
        assert_eq!(budzet.limity_na(2026, 11).kwota("Jedzenie"), Some(1000));
        assert_eq!(budzet.limity_na(2026, 12).kwota("Jedzenie"), None);
        assert_eq!(budzet.limity_na(2026, 10).kwota("Jedzenie"), None);
    }

    fn plik(urzadzenie: &str, id: &str, nazwa: &str, czas: i64) -> PlikUrzadzenia {
        PlikUrzadzenia {
            urzadzenie: urzadzenie.into(),
            zmiany: vec![Zmiana::Wpis {
                id: id.into(),
                wpis: wpis(-10, nazwa, "Jedzenie"),
                notatka: None,
                wyciag: None,
                czas: Czas(czas),
            }],
        }
    }

    #[test]
    fn odswiezenie_doklada_wpisy_z_innych_urzadzen_i_zachowuje_wlasne() {
        let mut budzet = Budzet::nowy("pc", vec![plik("pc", "p1", "chleb", 100)]);
        budzet.dodaj_wpis(wpis(-5, "kawa", "Jedzenie"), Czas(200));
        // Folder po synchronizacji: nowy plik telefonu, a własny plik jeszcze w starej wersji.
        let zmienione = budzet.odswiez(vec![
            plik("pc", "p1", "chleb", 100),
            plik("telefon", "t1", "zabka", 150),
        ]);
        assert!(zmienione);
        assert_eq!(
            nazwy(&budzet),
            vec![
                ("chleb", "Jedzenie"),
                ("zabka", "Jedzenie"),
                ("kawa", "Jedzenie")
            ]
        );
        // Czas własnych zmian się nie cofa.
        let zmiany = budzet.ustaw_limit(2026, 11, "Dom", 1, Czas(0));
        assert!(matches!(
            zmiany[0],
            Zmiana::Limit {
                czas: Czas(201),
                ..
            }
        ));
    }

    fn para(reczny: &str, z_wyciagu: &str) -> MozliwyDubel {
        MozliwyDubel {
            reczny: reczny.into(),
            z_wyciagu: z_wyciagu.into(),
        }
    }

    /// Telefon z wydatkiem z wyciągu („Biedronka”, 40 zł) i laptop z ręcznym („biedra”, 39 zł).
    fn biedronka_dwa_razy() -> Budzet {
        let telefon = PlikUrzadzenia {
            urzadzenie: "telefon".into(),
            zmiany: vec![z_wyciagu("b1", "Biedronka", "BIEDRONKA 1234", 1000)],
        };
        let mut laptop = Budzet::nowy("laptop", vec![telefon]);
        let zmiany = laptop.dodaj_wpis(wpis(-39, "biedra", "Jedzenie"), Czas(2000));
        let Zmiana::Wpis { id, .. } = &zmiany[0] else {
            panic!("{zmiany:?}");
        };
        assert_eq!(laptop.mozliwe_duble(), vec![para(id, "b1")]);
        laptop
    }

    #[test]
    fn reczny_wpis_dopisany_po_wyciagu_daje_mozliwy_dubel() {
        biedronka_dwa_razy();
    }

    #[test]
    fn rozne_chowa_pare_i_trafia_do_pliku_a_cofniecie_ja_przywraca() {
        let mut laptop = biedronka_dwa_razy();
        let dubel = laptop.mozliwe_duble()[0].clone();
        let zmiany = laptop.oznacz_rozne(&dubel, Czas(3000));
        assert_eq!(laptop.mozliwe_duble(), vec![]);
        assert_eq!(
            zmiany,
            vec![Zmiana::Rozne {
                reczny: dubel.reczny.clone(),
                z_wyciagu: "b1".into(),
                cofniete: false,
                czas: Czas(3000),
            }]
        );
        let zmiany = laptop.cofnij_rozne(&dubel, Czas(4000));
        assert_eq!(laptop.mozliwe_duble(), vec![dubel.clone()]);
        assert!(matches!(
            &zmiany[..],
            [Zmiana::Rozne { cofniete: true, .. }]
        ));
    }

    #[test]
    fn rozne_z_innego_urzadzenia_tez_chowa_pare() {
        let mut laptop = biedronka_dwa_razy();
        let dubel = laptop.mozliwe_duble()[0].clone();
        let telefon = PlikUrzadzenia {
            urzadzenie: "telefon".into(),
            zmiany: vec![
                z_wyciagu("b1", "Biedronka", "BIEDRONKA 1234", 1000),
                Zmiana::Rozne {
                    reczny: dubel.reczny.clone(),
                    z_wyciagu: dubel.z_wyciagu.clone(),
                    cofniete: false,
                    czas: Czas(5000),
                },
            ],
        };
        assert!(laptop.odswiez(vec![telefon]));
        assert_eq!(laptop.mozliwe_duble(), vec![]);
    }

    /// Laptop z ręcznym „biedra” 39 zł (28 lis, komentarz) i telefon z „Biedronka” 40 zł z banku
    /// (27 lis, kategoria Zakupy).
    fn para_do_polaczenia() -> (Budzet, MozliwyDubel) {
        let telefon = PlikUrzadzenia {
            urzadzenie: "telefon".into(),
            zmiany: vec![Zmiana::Wpis {
                id: "b1".into(),
                wpis: Wpis {
                    kwota_zl: -40,
                    nazwa: "Biedronka".into(),
                    kategoria: "Zakupy".into(),
                    data: Data::new(2026, 11, 27),
                },
                notatka: Some("BIEDRONKA 1234 39,99 PLN".into()),
                wyciag: Some("ing-1".into()),
                czas: Czas(1000),
            }],
        };
        let mut laptop = Budzet::nowy("laptop", vec![telefon]);
        laptop.dodaj_wpis_z_notatka(
            wpis(-39, "biedra", "Jedzenie"),
            Some("na weekend".into()),
            Czas(2000),
        );
        let dubel = laptop.mozliwe_duble()[0].clone();
        (laptop, dubel)
    }

    #[test]
    fn para_z_zaznaczonych_tylko_reczny_i_z_banku_w_dowolnej_kolejnosci() {
        let (mut laptop, dubel) = para_do_polaczenia();
        let reczny = dubel.reczny.clone();
        let ids = |lista: &[&str]| lista.iter().map(|id| id.to_string()).collect::<Vec<_>>();
        assert_eq!(
            laptop.para_z_zaznaczonych(&ids(&[&reczny, "b1"])),
            Some(dubel.clone())
        );
        assert_eq!(
            laptop.para_z_zaznaczonych(&ids(&["b1", &reczny])),
            Some(dubel.clone())
        );
        assert_eq!(laptop.para_z_zaznaczonych(&ids(&["b1"])), None);
        assert_eq!(laptop.para_z_zaznaczonych(&ids(&[&reczny, "brak"])), None);
        laptop.dodaj_wpis(wpis(-5, "kawa", "Kawiarnie"), Czas(2500));
        let drugi_reczny = laptop.wpisy()[2].id.clone();
        assert_eq!(
            laptop.para_z_zaznaczonych(&ids(&[&reczny, &drugi_reczny])),
            None,
            "dwa ręczne"
        );
        assert_eq!(
            laptop.para_z_zaznaczonych(&ids(&[&reczny, "b1", &drugi_reczny])),
            None,
            "trzy wpisy"
        );
    }

    #[test]
    fn ten_sam_zostawia_kwote_i_date_z_banku_a_nazwe_kategorie_i_komentarz_z_recznego() {
        let (mut laptop, dubel) = para_do_polaczenia();
        let (zmiany, _) = laptop.ten_sam(&dubel, Czas(3000)).unwrap();
        assert_eq!(zmiany.len(), 2);
        assert_eq!(laptop.wpisy().len(), 1);
        let zostal = &laptop.wpisy()[0];
        assert_eq!(zostal.id, "b1");
        assert_eq!(
            zostal.wpis,
            Wpis {
                kwota_zl: -40,
                nazwa: "biedra".into(),
                kategoria: "Jedzenie".into(),
                data: Data::new(2026, 11, 27),
            }
        );
        assert_eq!(
            zostal.notatka.as_deref(),
            Some("na weekend\nBIEDRONKA 1234 39,99 PLN")
        );
        assert_eq!(zostal.wyciag.as_deref(), Some("ing-1"));
        assert_eq!(laptop.mozliwe_duble(), vec![]);
        // Nazwa z ręcznego wpisu nie jest zapamiętywana dla przyszłych wyciągów.
        assert!(
            !zmiany
                .iter()
                .any(|z| matches!(z, Zmiana::NazwaZBanku { .. }))
        );
    }

    #[test]
    fn ten_sam_bez_komentarza_recznego_zostawia_komentarz_wpisu_z_banku() {
        let telefon = PlikUrzadzenia {
            urzadzenie: "telefon".into(),
            zmiany: vec![z_wyciagu("b1", "Biedronka", "mleko\nBIEDRONKA 1234", 1000)],
        };
        let mut laptop = Budzet::nowy("laptop", vec![telefon]);
        laptop.dodaj_wpis(wpis(-40, "biedra", "Jedzenie"), Czas(2000));
        let dubel = laptop.mozliwe_duble()[0].clone();
        laptop.ten_sam(&dubel, Czas(3000)).unwrap();
        assert_eq!(
            laptop.wpisy()[0].notatka.as_deref(),
            Some("mleko\nBIEDRONKA 1234")
        );
    }

    #[test]
    fn cofniecie_ten_sam_przywraca_oba_wpisy_jak_byly() {
        let (mut laptop, dubel) = para_do_polaczenia();
        let przed = laptop.wpisy().to_vec();
        let (_, decyzja) = laptop.ten_sam(&dubel, Czas(3000)).unwrap();
        let zmiany = laptop.cofnij_decyzje(&decyzja, Czas(4000));
        assert!(!zmiany.is_empty());
        assert_eq!(laptop.wpisy(), &przed[..]);
        assert_eq!(laptop.mozliwe_duble(), vec![dubel]);
    }

    #[test]
    fn cofniecie_roznych_przez_decyzje() {
        let (mut laptop, dubel) = para_do_polaczenia();
        let (_, decyzja) = laptop.rozne(&dubel, Czas(3000));
        assert_eq!(laptop.mozliwe_duble(), vec![]);
        laptop.cofnij_decyzje(&decyzja, Czas(4000));
        assert_eq!(laptop.mozliwe_duble(), vec![dubel]);
    }

    #[test]
    fn ten_sam_dla_nieistniejacej_pary_nic_nie_robi() {
        let (mut laptop, _) = para_do_polaczenia();
        assert_eq!(laptop.ten_sam(&para("nie-ma", "b1"), Czas(3000)), None);
        assert_eq!(laptop.wpisy().len(), 2);
    }

    #[test]
    fn ten_sam_z_innego_urzadzenia_tez_laczy() {
        let (mut laptop, dubel) = para_do_polaczenia();
        let (mut zmiany, _) = laptop.clone().ten_sam(&dubel, Czas(3000)).unwrap();
        let telefon = &mut laptop
            .pliki
            .iter()
            .find(|plik| plik.urzadzenie == "telefon")
            .unwrap()
            .clone();
        telefon.zmiany.append(&mut zmiany);
        assert!(laptop.odswiez(vec![telefon.clone()]));
        assert_eq!(laptop.wpisy().len(), 1);
        assert_eq!(laptop.mozliwe_duble(), vec![]);
    }

    #[test]
    fn odswiezenie_bez_zmian_w_folderze_nic_nie_zmienia() {
        let mut budzet = Budzet::nowy("pc", vec![plik("telefon", "t1", "zabka", 150)]);
        assert!(!budzet.odswiez(vec![plik("telefon", "t1", "zabka", 150)]));
    }

    fn nazwy_kategorii(budzet: &Budzet) -> Vec<String> {
        budzet
            .kategorie()
            .lista()
            .into_iter()
            .map(|opis| opis.nazwa)
            .collect()
    }

    #[test]
    fn nowa_kategoria_trafia_do_pliku_i_listy() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        let (zmiany, id) = budzet
            .dodaj_kategorie(" Zwierzęta ", "paw-print", "turkus", Czas(1000))
            .unwrap();
        assert_eq!(id, "Zwierzęta");
        assert_eq!(
            zmiany,
            vec![Zmiana::OpisKategorii {
                opis: OpisKategorii {
                    id: "Zwierzęta".into(),
                    nazwa: "Zwierzęta".into(),
                    ikona: "paw-print".into(),
                    kolor: "turkus".into(),
                },
                czas: Czas(1000),
            }]
        );
        assert_eq!(nazwy_kategorii(&budzet)[7], "Zwierzęta");
    }

    #[test]
    fn nowa_kategoria_z_zajeta_albo_pusta_nazwa_nic_nie_zapisuje() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        assert_eq!(
            budzet.dodaj_kategorie("dom", "house", "braz", Czas(1000)),
            Err(BladNazwy::Zajeta)
        );
        assert_eq!(
            budzet.dodaj_kategorie(" ", "house", "braz", Czas(1000)),
            Err(BladNazwy::Pusta)
        );
        assert_eq!(nazwy_kategorii(&budzet).len(), 8);
    }

    #[test]
    fn zmiana_nazwy_kategorii_widoczna_przy_dawnych_wpisach() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        budzet.dodaj_wpis(wpis(-12, "kawa", "Kawiarnie"), Czas(1000));
        let zmiany = budzet
            .opisz_kategorie(
                "Kawiarnie",
                "Kawa i ciastko",
                "coffee",
                "turkus",
                Czas(2000),
            )
            .unwrap();
        assert_eq!(zmiany.len(), 1);
        // wpis dalej ma id kategorii, a nazwa do pokazania jest nowa
        assert_eq!(nazwy(&budzet), [("kawa", "Kawiarnie")]);
        let opis = budzet.kategorie().opis("Kawiarnie");
        assert_eq!(
            (opis.nazwa.as_str(), opis.kolor.as_str()),
            ("Kawa i ciastko", "turkus")
        );
    }

    #[test]
    fn zmiana_nazwy_na_zajeta_nic_nie_zapisuje() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        assert_eq!(
            budzet.opisz_kategorie("Kawiarnie", "Jedzenie", "coffee", "pomar", Czas(2000)),
            Err(BladNazwy::Zajeta)
        );
        // ta sama nazwa przy zmianie samego koloru jest w porządku
        assert!(
            budzet
                .opisz_kategorie("Kawiarnie", "Kawiarnie", "coffee", "turkus", Czas(2000))
                .is_ok()
        );
    }

    #[test]
    fn usuniecie_kategorii_przenosi_wpisy_a_cofniecie_je_przywraca() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        budzet.dodaj_wpis(wpis(-12, "kawa", "Kawiarnie"), Czas(1000));
        budzet.dodaj_wpis(wpis(-39, "biedra", "Jedzenie"), Czas(1001));
        budzet.ustaw_limit(2026, 11, "Kawiarnie", 100, Czas(1002));
        assert_eq!(budzet.liczba_wpisow_kategorii("Kawiarnie"), 1);

        let (zmiany, usunieta) = budzet
            .usun_kategorie("Kawiarnie", "Jedzenie", Czas(2000))
            .unwrap();
        assert_eq!(
            zmiany,
            vec![Zmiana::UsunietaKategoria {
                id: "Kawiarnie".into(),
                cel: "Jedzenie".into(),
                czas: Czas(2000),
            }]
        );
        assert_eq!(
            nazwy(&budzet),
            [("kawa", "Jedzenie"), ("biedra", "Jedzenie")]
        );
        assert!(!nazwy_kategorii(&budzet).contains(&"Kawiarnie".to_string()));
        assert_eq!(budzet.limity_na(2026, 11).kwota("Kawiarnie"), None);

        budzet.przywroc_kategorie(&usunieta, Czas(3000));
        assert_eq!(
            nazwy(&budzet),
            [("kawa", "Kawiarnie"), ("biedra", "Jedzenie")]
        );
        assert_eq!(nazwy_kategorii(&budzet)[3], "Kawiarnie");
        assert_eq!(budzet.limity_na(2026, 11).kwota("Kawiarnie"), Some(100));
    }

    #[test]
    fn nie_da_sie_usunac_bez_kategorii_ani_przeniesc_do_samej_siebie() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        assert!(
            budzet
                .usun_kategorie("Bez kategorii", "Dom", Czas(1))
                .is_none()
        );
        assert!(budzet.usun_kategorie("Dom", "Dom", Czas(1)).is_none());
        budzet.usun_kategorie("Kawiarnie", "Dom", Czas(2)).unwrap();
        assert!(budzet.usun_kategorie("Kawiarnie", "Dom", Czas(3)).is_none());
        assert!(budzet.usun_kategorie("Dom", "Kawiarnie", Czas(4)).is_none());
    }

    #[test]
    fn nowe_wpisy_ze_slowa_usunietej_kategorii_trafiaja_do_celu() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        budzet
            .usun_kategorie("Kawiarnie", "Jedzenie", Czas(1))
            .unwrap();
        assert_eq!(budzet.pamiec().zgadnij("kawa"), "Jedzenie");
    }

    #[test]
    fn kolejnosc_kategorii_zapisana() {
        let mut budzet = Budzet::nowy("laptop", vec![]);
        let zmiany =
            budzet.ustaw_kolejnosc_kategorii(vec!["Dom".into(), "Jedzenie".into()], Czas(5));
        assert_eq!(
            zmiany,
            vec![Zmiana::KolejnoscKategorii {
                ids: vec!["Dom".into(), "Jedzenie".into()],
                czas: Czas(5),
            }]
        );
        assert_eq!(
            nazwy_kategorii(&budzet)[..3],
            ["Dom", "Jedzenie", "Transport"]
        );
    }
}
