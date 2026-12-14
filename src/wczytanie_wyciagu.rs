//! Wczytanie odczytanego wyciągu do budżetu i cofnięcie wczytania.
//!
//! Do budżetu trafiają tylko transakcje zaksięgowane, w PLN i niebędące przelewem między
//! własnymi kontami; resztę się liczy. Kwota zaokrąglona do złotego, pełny opis z banku
//! i dokładna kwota w notatce. Id wpisu wynika z samej transakcji, więc ta sama transakcja
//! wczytana na dwóch urządzeniach albo z dwóch nachodzących plików jest jednym wpisem.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use crate::budzet::Budzet;
use crate::kategorie::bez_polskich_liter;
use crate::plik_danych::{Czas, WczytanyWyciag, Zmiana};
use crate::szybki_wpis::Wpis;
use crate::wyciag::{Bank, OdczytanyWyciag, Transakcja};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WynikWczytania {
    pub id_wyciagu: String,
    pub bank: Bank,
    pub dodane: usize,
    /// Transakcje, które już są w budżecie (np. z nachodzącego wyciągu); nie nadpisywane.
    pub juz_byly: usize,
    pub w_toku: usize,
    pub inna_waluta: usize,
    pub wlasne_przelewy: usize,
    /// Kwota po zaokrągleniu do złotego daje 0 (np. 0,30 zł); takiego wpisu nie da się poprawić.
    pub za_zero_zl: usize,
}

/// Oddziela części notatki wpisu z wyciągu: surowa nazwa · tytuł · dokładna kwota.
const SEPARATOR_NOTATKI: &str = " · ";

/// Najwięcej słów w uproszczonej nazwie.
const NAJWIECEJ_SLOW: usize = 4;

/// Początki opisów Revoluta przed nazwą osoby albo firmy.
const PRZEDROSTKI: &[&str] = &[
    "transfer from ",
    "transfer to ",
    "payment from ",
    "payment to ",
    "money added from ",
    "from ",
    "to ",
];

/// Formy prawne bez skrótów z kropkami (te odpadają same): przed nimi nazwa, po nich
/// tylko dalszy ciąg formy, oddział albo adres.
const FORMY_PRAWNE_UCINAJACE: &[&str] = &[
    "sp", "sp.", "spolka", "sp.z", "sp.j.", "sp.k.", "gmbh", "ltd", "ltd.", "limited", "inc",
    "inc.", "llc", "bv", "b.v.", "sarl", "s.r.o.",
];
/// Formy prawne, po których bywa jeszcze nazwa sklepu („JMP S.A. BIEDRONKA”).
const FORMY_PRAWNE_POMIJANE: &[&str] = &["sa", "s.a.", "s.a", "sc", "s.c.", "s.c"];
/// Pierwsze słowo po gwiazdce, które mówi o usłudze, a nie o sprzedawcy („UBER *TRIP”).
const USLUGI_PO_GWIAZDCE: &[&str] = &["trip", "eats"];
/// Początek adresu – reszta to ulica, kod i miasto.
const ADRESY: &[&str] = &["ul.", "ul", "al.", "os.", "pl."];
/// Słowa bez znaczenia na końcu nazwy („LIDL SKLEP 123” → „Lidl”).
const DOPISKI_NA_KONCU: &[&str] = &["sklep", "nr", "k.", "oddzial", "filia", "punkt"];
/// Miasta dopisywane przez terminale (bez polskich liter): za nimi już tylko miejsce
/// („DECATHLON WROCLAW KORONA” → „Decathlon”).
const MIASTA: &[&str] = &[
    "warszawa",
    "warsaw",
    "krakow",
    "cracow",
    "lodz",
    "wroclaw",
    "poznan",
    "gdansk",
    "gdynia",
    "sopot",
    "szczecin",
    "bydgoszcz",
    "lublin",
    "bialystok",
    "katowice",
    "czestochowa",
    "radom",
    "torun",
    "sosnowiec",
    "kielce",
    "rzeszow",
    "gliwice",
    "zabrze",
    "olsztyn",
    "bytom",
    "rybnik",
    "opole",
    "tychy",
    "elblag",
    "plock",
    "walbrzych",
    "tarnow",
    "chorzow",
    "koszalin",
    "kalisz",
    "legnica",
    "dublin",
    "london",
    "vilnius",
    "tallinn",
    "luxembourg",
    "amsterdam",
    "berlin",
    "praha",
    "prague",
    "wien",
    "vienna",
    "paris",
];
/// Kody i nazwy krajów na końcu nazwy.
const KRAJE_NA_KONCU: &[&str] = &[
    "pl", "pol", "polska", "poland", "ie", "irl", "lt", "ltu", "ee", "est", "lu", "lux", "gb",
    "gbr", "nl", "nld", "de", "deu", "us", "usa",
];
/// Końcówki adresów stron, po których nazwa ze słowa „allegro.pl” to „Allegro”.
const DOMENY: &[&str] = &[
    "pl", "com", "eu", "net", "org", "io", "de", "co", "uk", "app",
];

/// Nazwa do listy z surowej nazwy z banku: bez numerów, kodów sklepów, miast, adresów
/// i form prawnych, z wielką literą na początku słów, np. „ZABKA ZA123 K.1 WROCLAW” →
/// „Zabka”. Pusty tekst, gdy nie zostaje żadne słowo.
pub fn uprosc_nazwe(surowa: &str) -> String {
    let tekst = surowa.replace(['"', '„', '”'], " ");
    // Po przecinku albo średniku: miasto, oddział.
    let tekst = tekst.split([',', ';']).next().unwrap_or_default().trim();
    let tekst = bez_przedrostka(tekst);
    let tekst = bez_posrednika_platnosci(tekst);

    let mut slowa: Vec<&str> = Vec::new();
    // Słowo z cyfrą pominięte tuż przed bieżącym – nazwą, gdy dalej stoi forma prawna („P4 SP. Z O.O.”).
    let mut pominiete_z_cyfra: Option<&str> = None;
    for slowo in tekst.split_whitespace() {
        let poprzednie_z_cyfra = pominiete_z_cyfra.take();
        let male = slowo.to_lowercase();
        let male = bez_polskich_liter(&male);
        if ["-", "|", "/"].contains(&male.as_str()) {
            if slowa.is_empty() {
                continue;
            }
            break;
        }
        if ADRESY.contains(&male.as_str()) || male.starts_with("ul.") {
            break;
        }
        if let Some(nazwa) = nazwa_z_domeny(&male) {
            // Adres strony to cała nazwa (np. „allegro.pl SP. Z O.O.”); dalej tylko dopiski.
            if slowa.is_empty() {
                return wielkie_litery(&[nazwa]);
            }
            break;
        }
        if slowo.chars().any(|znak| znak.is_ascii_digit()) {
            // Numer sklepu, kod, data albo kwota: dalej już tylko miejsce.
            if slowa.is_empty() {
                if slowo.chars().any(char::is_alphabetic) {
                    pominiete_z_cyfra = Some(slowo);
                }
                continue;
            }
            break;
        }
        if FORMY_PRAWNE_UCINAJACE.contains(&male.as_str()) {
            if let (true, Some(nazwa)) = (slowa.is_empty(), poprzednie_z_cyfra) {
                slowa.push(nazwa);
            }
            break;
        }
        if !slowa.is_empty() && MIASTA.contains(&male.as_str()) {
            break;
        }
        if FORMY_PRAWNE_POMIJANE.contains(&male.as_str()) || czy_skrot_z_kropkami(slowo) {
            continue;
        }
        slowa.push(slowo);
    }
    while slowa.len() > 1 {
        let ostatnie = bez_polskich_liter(&slowa[slowa.len() - 1].to_lowercase());
        if DOPISKI_NA_KONCU.contains(&ostatnie.as_str())
            || KRAJE_NA_KONCU.contains(&ostatnie.as_str())
        {
            slowa.pop();
        } else {
            break;
        }
    }
    slowa.truncate(NAJWIECEJ_SLOW);
    wielkie_litery(&slowa)
}

/// Surowa nazwa z banku zapisana na początku opisu z banku (ostatnia linia notatki wpisu
/// z wyciągu, pod komentarzem użytkownika) – klucz dla `Zmiana::NazwaZBanku`, gdy
/// użytkownik poprawi nazwę takiego wpisu.
pub fn surowa_nazwa(notatka: &str) -> &str {
    let opis = opis_z_banku(notatka);
    opis.split(SEPARATOR_NOTATKI).next().unwrap_or(opis)
}

/// Notatka wpisu z wyciągu: „komentarz\nopis z banku” albo sam opis (bez komentarza).
pub fn opis_z_banku(notatka: &str) -> &str {
    notatka.rsplit('\n').next().unwrap_or(notatka)
}

/// Komentarz użytkownika z notatki wpisu; przy wpisie z wyciągu to linia nad opisem z banku.
pub fn komentarz_z_notatki(notatka: &str, z_wyciagu: bool) -> Option<&str> {
    let komentarz = match z_wyciagu {
        true => notatka.rsplit_once('\n').map(|(komentarz, _)| komentarz)?,
        false => notatka,
    };
    (!komentarz.is_empty()).then_some(komentarz)
}

/// Nowa notatka wpisu po zmianie komentarza; opis z banku zostaje bez zmian pod komentarzem.
pub fn notatka_z_komentarzem(
    stara: Option<&str>,
    z_wyciagu: bool,
    komentarz: Option<&str>,
) -> Option<String> {
    let komentarz = komentarz
        .map(str::trim)
        .filter(|komentarz| !komentarz.is_empty());
    let opis = stara.filter(|_| z_wyciagu).map(opis_z_banku);
    match (komentarz, opis) {
        (Some(komentarz), Some(opis)) => Some(format!("{komentarz}\n{opis}")),
        (Some(tekst), None) | (None, Some(tekst)) => Some(tekst.to_string()),
        (None, None) => None,
    }
}

fn bez_przedrostka(tekst: &str) -> &str {
    PRZEDROSTKI
        .iter()
        .find(|przedrostek| {
            tekst
                .get(..przedrostek.len())
                .is_some_and(|poczatek| poczatek.eq_ignore_ascii_case(przedrostek))
        })
        .map(|przedrostek| tekst[przedrostek.len()..].trim_start())
        .unwrap_or(tekst)
}

/// „PAYPAL *NETFLIX” → „NETFLIX”: jedno słowo przed gwiazdką to pośrednik płatności.
fn bez_posrednika_platnosci(tekst: &str) -> Cow<'_, str> {
    match tekst.split_once('*') {
        Some((przed, po))
            if !przed.trim().is_empty()
                && przed.split_whitespace().count() == 1
                && po.chars().any(char::is_alphabetic) =>
        {
            let po = po.trim_start_matches('*').trim();
            let pierwsze = po.split_whitespace().next().unwrap_or_default();
            if USLUGI_PO_GWIAZDCE.contains(&pierwsze.to_lowercase().as_str()) {
                // „UBER *TRIP”: po gwiazdce rodzaj usługi, sprzedawcą jest firma przed nią.
                Cow::Owned(format!("{} {po}", przed.trim()))
            } else {
                Cow::Borrowed(po)
            }
        }
        _ => Cow::Borrowed(tekst),
    }
}

/// „allegro.pl”, „www.zalando.pl”, „bolt.eu/o/123” → nazwa strony bez końcówki.
fn nazwa_z_domeny(male: &str) -> Option<&str> {
    let adres = male.strip_prefix("https://").unwrap_or(male);
    let adres = adres.strip_prefix("www.").unwrap_or(adres);
    let adres = adres.split('/').next().unwrap_or_default();
    let czesci: Vec<&str> = adres.split('.').collect();
    let [.., nazwa, koncowka] = czesci.as_slice() else {
        return None;
    };
    let poprawna = czesci.iter().all(|czesc| {
        !czesc.is_empty()
            && czesc
                .chars()
                .all(|znak| znak.is_ascii_alphanumeric() || znak == '-')
    });
    (poprawna && DOMENY.contains(koncowka) && nazwa.chars().any(|z| z.is_ascii_alphabetic()))
        .then_some(*nazwa)
}

/// „P.H.U.”, „O.O.” – same litery rozdzielone kropkami.
fn czy_skrot_z_kropkami(slowo: &str) -> bool {
    slowo.matches('.').count() >= 2
        && slowo
            .split('.')
            .all(|czesc| czesc.chars().count() <= 1 && czesc.chars().all(char::is_alphabetic))
}

/// Wielka litera na początku słów: słowo pisane samymi wielkimi albo samymi małymi
/// literami zmienia się na „Zabka”, mieszane („McDonald's”) zostaje.
fn wielkie_litery(slowa: &[&str]) -> String {
    slowa
        .iter()
        .map(|slowo| {
            let ma_wielkie = slowo.chars().any(char::is_uppercase);
            let ma_male = slowo.chars().any(char::is_lowercase);
            if ma_wielkie && ma_male {
                slowo.to_string()
            } else {
                slowo
                    .to_lowercase()
                    .split('-')
                    .map(pierwsza_wielka)
                    .collect::<Vec<_>>()
                    .join("-")
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn pierwsza_wielka(slowo: &str) -> String {
    let mut znaki = slowo.chars();
    match znaki.next() {
        Some(pierwszy) => pierwszy.to_uppercase().chain(znaki).collect(),
        None => String::new(),
    }
}

/// Kwota w groszach do pełnego złotego, połówki od zera: −39,50 → −40, 39,49 → 39.
fn zaokraglij_do_zlotego(kwota_gr: i64) -> i64 {
    let zlote = (kwota_gr.abs() + 50) / 100;
    if kwota_gr < 0 { -zlote } else { zlote }
}

/// „−39,99 zł” / „+5000,00 zł”.
fn dokladna_kwota(kwota_gr: i64) -> String {
    let znak = if kwota_gr < 0 { '−' } else { '+' };
    let grosze = kwota_gr.abs();
    format!("{znak}{},{:02} zł", grosze / 100, grosze % 100)
}

fn notatka(transakcja: &Transakcja) -> String {
    [
        transakcja.kontrahent.trim().to_string(),
        transakcja.tytul.trim().to_string(),
        dokladna_kwota(transakcja.kwota_gr),
    ]
    .into_iter()
    .filter(|czesc| !czesc.is_empty())
    .collect::<Vec<_>>()
    .join(SEPARATOR_NOTATKI)
}

/// Nazwa z banku, z której powstaje nazwa wpisu: kontrahent, a bez niego tytuł.
fn surowa_z_transakcji(transakcja: &Transakcja) -> &str {
    let kontrahent = transakcja.kontrahent.trim();
    if kontrahent.is_empty() {
        transakcja.tytul.trim()
    } else {
        kontrahent
    }
}

/// 64-bitowy skrót FNV-1a – ten sam na każdym urządzeniu i w każdej wersji programu
/// (w przeciwieństwie do skrótów z biblioteki standardowej).
fn fnv1a(tekst: &str) -> u64 {
    let mut skrot: u64 = 0xcbf2_9ce4_8422_2325;
    for bajt in tekst.bytes() {
        skrot ^= u64::from(bajt);
        skrot = skrot.wrapping_mul(0x0000_0100_0000_01b3);
    }
    skrot
}

fn przedrostek_banku(bank: Bank) -> &'static str {
    match bank {
        Bank::Ing => "ing",
        Bank::Revolut => "revolut",
    }
}

/// Wszystko, co opisuje transakcję w pliku (bez stanu, który zmienia się z czasem).
fn opis_transakcji(bank: Bank, transakcja: &Transakcja) -> String {
    let data = transakcja.data;
    format!(
        "{}|{:04}-{:02}-{:02}|{}|{}|{}|{}|{}",
        bank.nazwa(),
        data.rok,
        data.miesiac,
        data.dzien,
        transakcja.kwota_gr,
        transakcja.waluta.trim(),
        transakcja.kontrahent.trim(),
        transakcja.tytul.trim(),
        transakcja.konto.trim()
    )
}

/// Id wpisu: numer z banku, a bez niego skrót transakcji z numerem kolejnym dla
/// identycznych transakcji w pliku (`ktora` od 1).
fn id_wpisu(bank: Bank, transakcja: &Transakcja, ktora: usize) -> String {
    let przedrostek = przedrostek_banku(bank);
    let numer: Option<String> = transakcja.numer.as_ref().map(|numer| {
        numer
            .chars()
            .filter(|znak| znak.is_ascii_alphanumeric() || matches!(znak, '-' | '_' | '.'))
            .collect()
    });
    match numer {
        Some(numer) if !numer.is_empty() => format!("{przedrostek}-{numer}"),
        _ => {
            let skrot = fnv1a(&format!("{}|{ktora}", opis_transakcji(bank, transakcja)));
            format!("{przedrostek}-{skrot:016x}")
        }
    }
}

/// Id wyciągu: bank, okres i skrót wszystkich transakcji – ten sam plik na dwóch
/// urządzeniach daje to samo id, inny plik z tego samego okresu – inne.
fn id_wyciagu(wyciag: &OdczytanyWyciag) -> String {
    let wszystkie: Vec<String> = wyciag
        .transakcje
        .iter()
        .map(|transakcja| {
            let stan = if transakcja.zaksiegowana { "z" } else { "t" };
            let numer = transakcja.numer.as_deref().unwrap_or_default();
            format!(
                "{}|{numer}|{stan}",
                opis_transakcji(wyciag.bank, transakcja)
            )
        })
        .collect();
    let skrot = fnv1a(&wszystkie.join("\n")) as u32;
    format!(
        "{}-{:04}-{:02}-{:02}-{:04}-{:02}-{:02}-{skrot:08x}",
        przedrostek_banku(wyciag.bank),
        wyciag.od.rok,
        wyciag.od.miesiac,
        wyciag.od.dzien,
        wyciag.do_.rok,
        wyciag.do_.miesiac,
        wyciag.do_.dzien
    )
}

impl Budzet {
    /// Zwraca zmiany do dopisania (jeden zapis) i podsumowanie.
    pub fn wczytaj_wyciag(
        &mut self,
        wyciag: &OdczytanyWyciag,
        plik: &str,
        teraz: Czas,
    ) -> (Vec<Zmiana>, WynikWczytania) {
        let id = id_wyciagu(wyciag);
        let mut wynik = WynikWczytania {
            id_wyciagu: id.clone(),
            bank: wyciag.bank,
            dodane: 0,
            juz_byly: 0,
            w_toku: 0,
            inna_waluta: 0,
            wlasne_przelewy: 0,
            za_zero_zl: 0,
        };
        let czas = self.nastepny_czas(teraz);
        let dane = self.dane();
        let w_budzecie: HashSet<&str> = dane.wpisy.iter().map(|z| z.id.as_str()).collect();
        let mut dodane_id: HashSet<String> = HashSet::new();
        let mut identyczne: HashMap<String, usize> = HashMap::new();
        let mut zmiany = Vec::new();
        for transakcja in &wyciag.transakcje {
            // W toku przed resztą: wróci z następnym wyciągiem i wtedy się rozstrzygnie.
            if !transakcja.zaksiegowana {
                wynik.w_toku += 1;
                continue;
            }
            if transakcja.wlasny_przelew {
                wynik.wlasne_przelewy += 1;
                continue;
            }
            if !transakcja.waluta.trim().eq_ignore_ascii_case("PLN") {
                wynik.inna_waluta += 1;
                continue;
            }
            let ktora = identyczne
                .entry(opis_transakcji(wyciag.bank, transakcja))
                .or_default();
            *ktora += 1;
            let id_wpisu = id_wpisu(wyciag.bank, transakcja, *ktora);
            if w_budzecie.contains(id_wpisu.as_str())
                || dodane_id.contains(&id_wpisu)
                || dane.usuniete_z_wyciagow.contains(&id_wpisu)
            {
                wynik.juz_byly += 1;
                continue;
            }
            // Po sprawdzeniu „już były”: wpis 0 zł zapisany przez starszą wersję liczy się tam.
            let kwota_zl = zaokraglij_do_zlotego(transakcja.kwota_gr);
            if kwota_zl == 0 {
                wynik.za_zero_zl += 1;
                continue;
            }
            let surowa = surowa_z_transakcji(transakcja);
            let nazwa = match dane.nazwy_z_banku.get(surowa) {
                Some(poprawiona) => poprawiona.clone(),
                None => {
                    let uproszczona = uprosc_nazwe(surowa);
                    if uproszczona.is_empty() {
                        wyciag.bank.nazwa().to_string()
                    } else {
                        uproszczona
                    }
                }
            };
            let kategoria = dane.pamiec.zgadnij_z_tytulem(&nazwa, &transakcja.tytul);
            dodane_id.insert(id_wpisu.clone());
            zmiany.push(Zmiana::Wpis {
                id: id_wpisu,
                wpis: Wpis {
                    kwota_zl,
                    nazwa,
                    kategoria,
                    data: transakcja.data,
                },
                notatka: Some(notatka(transakcja)),
                wyciag: Some(id.clone()),
                czas,
            });
            wynik.dodane += 1;
        }
        let juz_z_tego_wyciagu = dane
            .wpisy
            .iter()
            .filter(|z| z.wyciag.as_deref() == Some(id.as_str()))
            .count();
        zmiany.push(Zmiana::Wyciag {
            wyciag: WczytanyWyciag {
                id,
                bank: wyciag.bank,
                pierwszy_dzien: wyciag.od,
                ostatni_dzien: wyciag.do_,
                plik: plik.to_string(),
                liczba_wpisow: juz_z_tego_wyciagu + wynik.dodane,
            },
            czas,
        });
        (self.zastosuj(zmiany), wynik)
    }

    /// Cofa wczytanie: usuwa wpisy z tym znacznikiem wyciągu (także poprawione przez
    /// użytkownika), a wyciąg zostaje z liczbą wpisów 0 – nie liczy się już jako wczytany.
    pub fn cofnij_wyciag(&mut self, id_wyciagu: &str, teraz: Czas) -> Vec<Zmiana> {
        let dane = self.dane();
        let do_usuniecia: Vec<String> = dane
            .wpisy
            .iter()
            .filter(|z| z.wyciag.as_deref() == Some(id_wyciagu))
            .map(|z| z.id.clone())
            .collect();
        let wyciag = dane.wyciagi.iter().find(|w| w.id == id_wyciagu).cloned();
        if do_usuniecia.is_empty() && wyciag.is_none() {
            return Vec::new();
        }
        let czas = self.nastepny_czas(teraz);
        let mut zmiany: Vec<Zmiana> = do_usuniecia
            .into_iter()
            .map(|id| Zmiana::Usuniecie { id, czas })
            .collect();
        if let Some(wyciag) = wyciag {
            zmiany.push(Zmiana::Wyciag {
                wyciag: WczytanyWyciag {
                    liczba_wpisow: 0,
                    ..wyciag
                },
                czas,
            });
        }
        self.zastosuj(zmiany)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Data;
    use crate::scalanie::{PlikUrzadzenia, ZapisanyWpis};
    use crate::wyciag::odczytaj_wyciag;

    fn transakcja(kwota_gr: i64, kontrahent: &str, tytul: &str) -> Transakcja {
        Transakcja {
            numer: None,
            data: Data::new(2026, 11, 25),
            kwota_gr,
            waluta: "PLN".into(),
            kontrahent: kontrahent.into(),
            tytul: tytul.into(),
            konto: "Current".into(),
            zaksiegowana: true,
            wlasny_przelew: false,
        }
    }

    fn z_numerem(numer: &str, kwota_gr: i64, kontrahent: &str) -> Transakcja {
        Transakcja {
            numer: Some(numer.into()),
            konto: "Konto Jana".into(),
            ..transakcja(kwota_gr, kontrahent, "Płatność kartą")
        }
    }

    fn wyciag(bank: Bank, transakcje: Vec<Transakcja>) -> OdczytanyWyciag {
        OdczytanyWyciag {
            bank,
            od: Data::new(2026, 11, 1),
            do_: Data::new(2026, 11, 28),
            transakcje,
        }
    }

    fn kwoty(budzet: &Budzet) -> Vec<i64> {
        budzet.wpisy().iter().map(|z| z.wpis.kwota_zl).collect()
    }

    fn nazwy(budzet: &Budzet) -> Vec<&str> {
        budzet
            .wpisy()
            .iter()
            .map(|z| z.wpis.nazwa.as_str())
            .collect()
    }

    fn bez(urzadzenie: &str) -> Budzet {
        Budzet::nowy(urzadzenie, vec![])
    }

    // --- kwota ---

    #[test]
    fn kwota_do_pelnego_zlotego_polowki_od_zera() {
        let mut budzet = bez("pc");
        let transakcje = [-3949, -3950, -3999, 3950, 3949, -50]
            .into_iter()
            .enumerate()
            .map(|(i, gr)| z_numerem(&i.to_string(), gr, "ZABKA ZA123 K.1 WROCLAW"))
            .collect();
        budzet.wczytaj_wyciag(&wyciag(Bank::Ing, transakcje), "a.csv", Czas(1));
        assert_eq!(kwoty(&budzet), vec![-39, -40, -40, 40, 39, -1]);
    }

    fn grosze() -> Vec<Transakcja> {
        vec![
            z_numerem("1", -30, "ING BANK SLASKI"),
            z_numerem("2", -1200, "Kawiarnia Ziarno"),
            z_numerem("3", 49, "Odsetki"),
        ]
    }

    #[test]
    fn kwota_zero_po_zaokragleniu_pominieta_i_liczona_osobno() {
        let mut budzet = bez("pc");
        let (_, wynik) = budzet.wczytaj_wyciag(&wyciag(Bank::Ing, grosze()), "a.csv", Czas(1));
        assert_eq!(kwoty(&budzet), vec![-12]);
        assert_eq!((wynik.dodane, wynik.za_zero_zl, wynik.juz_byly), (1, 2, 0));
        assert_eq!(budzet.dane().wyciagi[0].liczba_wpisow, 1);
    }

    #[test]
    fn kwota_zero_przy_drugim_wczytaniu_dalej_pominieta_a_nie_juz_byla() {
        let mut budzet = bez("pc");
        budzet.wczytaj_wyciag(&wyciag(Bank::Ing, grosze()), "a.csv", Czas(1));
        let (_, drugi) = budzet.wczytaj_wyciag(&wyciag(Bank::Ing, grosze()), "a.csv", Czas(2));
        assert_eq!(kwoty(&budzet), vec![-12]);
        assert_eq!((drugi.dodane, drugi.za_zero_zl, drugi.juz_byly), (0, 2, 1));
    }

    #[test]
    fn wpis_zero_zl_zapisany_wczesniej_zostaje_i_liczy_sie_jako_juz_byl() {
        // Starsze wersje dopisywały 0 zł z wyciągu; taki wpis zostaje bez zmian.
        let mut stary = bez("pc");
        let zero = Zmiana::Wpis {
            id: id_wpisu(Bank::Ing, &grosze()[0], 1),
            wpis: Wpis {
                kwota_zl: 0,
                nazwa: "ING".into(),
                kategoria: String::new(),
                data: Data::new(2026, 11, 25),
            },
            notatka: None,
            wyciag: None,
            czas: Czas(1),
        };
        stary.zastosuj(vec![zero]);
        let (_, wynik) = stary.wczytaj_wyciag(&wyciag(Bank::Ing, grosze()), "a.csv", Czas(2));
        assert_eq!(kwoty(&stary), vec![0, -12]);
        assert_eq!((wynik.dodane, wynik.za_zero_zl, wynik.juz_byly), (1, 1, 1));
    }

    // --- pomijane ---

    #[test]
    fn pomija_w_toku_inna_walute_i_wlasne_przelewy_i_liczy_je_osobno() {
        let mut budzet = bez("pc");
        let w_toku = Transakcja {
            zaksiegowana: false,
            ..transakcja(-8710, "LIDL SKLEP 123", "")
        };
        let euro = Transakcja {
            waluta: "EUR".into(),
            ..transakcja(-320, "Cafe Exemple", "Card Payment")
        };
        let wlasny = Transakcja {
            wlasny_przelew: true,
            ..transakcja(30000, "Top-up by *0000", "Topup")
        };
        // W toku i własny naraz liczy się jako w toku: wróci z następnym wyciągiem.
        let wlasny_w_toku = Transakcja {
            zaksiegowana: false,
            wlasny_przelew: true,
            ..transakcja(-15000, "Revolut**1234* Dublin IE", "")
        };
        let kawa = transakcja(-1200, "Kawiarnia Ziarno", "Card Payment");
        let (zmiany, wynik) = budzet.wczytaj_wyciag(
            &wyciag(
                Bank::Revolut,
                vec![w_toku, euro, wlasny, wlasny_w_toku, kawa],
            ),
            "r.csv",
            Czas(1),
        );
        assert_eq!(nazwy(&budzet), vec!["Kawiarnia Ziarno"]);
        assert_eq!(
            (
                wynik.dodane,
                wynik.juz_byly,
                wynik.w_toku,
                wynik.inna_waluta,
                wynik.wlasne_przelewy
            ),
            (1, 0, 2, 1, 1)
        );
        assert_eq!(wynik.bank, Bank::Revolut);
        // Jeden wpis i jeden wyciąg – wszystko w jednej liście zmian.
        assert_eq!(zmiany.len(), 2);
    }

    // --- nazwa ---

    #[test]
    fn upraszczanie_nazw_z_ing() {
        let przyklady = [
            ("ZABKA ZA123 K.1 WROCLAW", "Zabka"),
            ("ŻABKA Z1234 K.1 ŁÓDŹ", "Żabka"),
            ("JMP S.A. BIEDRONKA 1234 WARSZAWA", "Jmp Biedronka"),
            ("LIDL SKLEP 123", "Lidl"),
            ("LIDL SP. Z O.O. SP.K. 1234", "Lidl"),
            (r#"FIRMA "KRZAK" SP. Z O.O.;ODDZIAŁ PÓŁNOC"#, "Firma Krzak"),
            ("ROSSMANN SDP SP. Z O.O. ŁÓDŹ", "Rossmann Sdp"),
            ("P.H.U. KWIATEK POZNAN", "Kwiatek"),
            ("ORLEN STACJA NR 4141 KRAKOW", "Orlen Stacja"),
            ("allegro.pl SP. Z O.O. POZNAN", "Allegro"),
            ("WWW.ZALANDO.PL", "Zalando"),
            ("BOLT.EU/O/2611271234 Tallinn EE", "Bolt"),
            ("PAYPAL *NETFLIX 35314369001 LU", "Netflix"),
            ("SUMUP *KAWIARNIA ZIARNO WROCLAW", "Kawiarnia Ziarno"),
            ("GOOGLE *YOUTUBE PREMIUM", "Youtube Premium"),
            // Po gwiazdce rodzaj usługi, nie sprzedawca: firma zostaje.
            ("UBER *TRIP", "Uber Trip"),
            ("UBER *EATS", "Uber Eats"),
            // Nazwa z cyfrą tuż przed formą prawną to cała nazwa.
            ("P4 SP. Z O.O.", "P4"),
            ("P4 SP. Z O.O. WARSZAWA", "P4"),
            ("123 SP. Z O.O.", ""),
            (
                "JAN TESTOWY UL. ZMYŚLONA 1/2 00-001 GDZIEKOLWIEK",
                "Jan Testowy",
            ),
            ("ANNA KOWALSKA-NOWAK", "Anna Kowalska-Nowak"),
            (
                "ING BANK ŚLĄSKI S.A. UL.WYMYŚLONA 1 00-000 PRZYKŁADOWO",
                "Ing Bank Śląski",
            ),
            ("KAWIARNIA POD LIPA - RYNEK 5", "Kawiarnia Pod Lipa"),
            // Miasto w środku: dalej centrum handlowe albo dzielnica.
            ("DECATHLON WROCLAW KORONA", "Decathlon"),
            ("IKEA WARSZAWA JANKI", "Ikea"),
            ("UBER AMSTERDAM NLD", "Uber"),
            ("WOLT WARSAW", "Wolt"),
            ("ZALANDO PAYMENTS GMBH MUHLENSTRASSE 13", "Zalando Payments"),
            ("Google Play Apps Dublin", "Google Play Apps"),
        ];
        for (surowa, oczekiwana) in przyklady {
            assert_eq!(uprosc_nazwe(surowa), oczekiwana, "{surowa}");
        }
    }

    #[test]
    fn upraszczanie_nazw_z_revoluta() {
        let przyklady = [
            ("Piekarnia Pod Lipą", "Piekarnia Pod Lipą"),
            (r#"Sklep "Mrówka", Opole"#, "Sklep Mrówka"),
            ("Uber", "Uber"),
            ("McDonald's", "McDonald's"),
            ("Transfer from Jan Testowy", "Jan Testowy"),
            ("To Anna Kowalska", "Anna Kowalska"),
            ("Google *YouTube", "YouTube"),
            ("Amazon.de", "Amazon"),
            ("lidl", "Lidl"),
        ];
        for (surowa, oczekiwana) in przyklady {
            assert_eq!(uprosc_nazwe(surowa), oczekiwana, "{surowa}");
        }
    }

    #[test]
    fn nazwa_bez_liter_daje_pusty_tekst() {
        assert_eq!(uprosc_nazwe(""), "");
        assert_eq!(uprosc_nazwe("  1234 / 5678 "), "");
    }

    #[test]
    fn pusty_kontrahent_nazwa_z_tytulu_a_bez_tytulu_nazwa_banku() {
        let mut budzet = bez("pc");
        let odsetki = z_numerem("1", 321, "");
        let odsetki = Transakcja {
            tytul: "Kap.odsetek od lokat".into(),
            ..odsetki
        };
        let oplata = Transakcja {
            tytul: "Opłata za kartę 11.2026".into(),
            ..z_numerem("2", -700, "")
        };
        let nic = Transakcja {
            tytul: "".into(),
            ..z_numerem("3", -100, " ")
        };
        budzet.wczytaj_wyciag(&wyciag(Bank::Ing, vec![odsetki, oplata, nic]), "a", Czas(1));
        assert_eq!(
            nazwy(&budzet),
            vec!["Kap.odsetek Od Lokat", "Opłata Za Kartę", "ING"]
        );
    }

    #[test]
    fn nazwa_poprawiona_przez_uzytkownika_dla_nazwy_z_banku() {
        let poprawka = PlikUrzadzenia {
            urzadzenie: "telefon".into(),
            zmiany: vec![Zmiana::NazwaZBanku {
                surowa: "ZABKA ZA123 K.1 WROCLAW".into(),
                nazwa: "Żabka pod pracą".into(),
                czas: Czas(1),
            }],
        };
        let mut budzet = Budzet::nowy("pc", vec![poprawka]);
        let transakcje = vec![
            z_numerem("1", -3999, "ZABKA ZA123 K.1 WROCLAW"),
            z_numerem("2", -1000, "ZABKA ZA999 K.1 WROCLAW"),
        ];
        budzet.wczytaj_wyciag(&wyciag(Bank::Ing, transakcje), "a", Czas(2));
        assert_eq!(nazwy(&budzet), vec!["Żabka pod pracą", "Zabka"]);
    }

    // --- kategoria ---

    #[test]
    fn kategoria_zgadywana_po_uproszczonej_nazwie_jak_przy_recznym_wpisie() {
        let poprawka = PlikUrzadzenia {
            urzadzenie: "telefon".into(),
            zmiany: vec![Zmiana::PoprawkaKategorii {
                nazwa: "orlen stacja".into(),
                kategoria: "Kawiarnie".into(),
                czas: Czas(1),
            }],
        };
        let mut budzet = Budzet::nowy("pc", vec![poprawka]);
        let transakcje = vec![
            z_numerem("1", -3999, "ŻABKA Z1234 K.1 ŁÓDŹ"),
            z_numerem("2", -1000, "ORLEN STACJA NR 4141 KRAKOW"),
            z_numerem("3", -1000, "PHU COŚ TAM"),
        ];
        budzet.wczytaj_wyciag(&wyciag(Bank::Ing, transakcje), "a", Czas(2));
        let kategorie: Vec<&str> = budzet
            .wpisy()
            .iter()
            .map(|z| z.wpis.kategoria.as_str())
            .collect();
        assert_eq!(kategorie, vec!["Jedzenie", "Kawiarnie", "Bez kategorii"]);
    }

    #[test]
    fn nazwa_bez_kategorii_bierze_kategorie_z_tytulu_przelewu() {
        let mut budzet = bez("pc");
        let transakcje = vec![
            Transakcja {
                tytul: "Wynagrodzenie za październik".into(),
                ..z_numerem("1", 500000, "FIRMA KRZAK SP. Z O.O.")
            },
            Transakcja {
                tytul: "Czynsz listopad".into(),
                ..z_numerem("2", -180000, "JAN KOWALSKI")
            },
            Transakcja {
                tytul: "Płatność kartą 26.11.2026 Nr karty 1111xx0000".into(),
                ..z_numerem("3", -1000, "PHU COŚ TAM")
            },
            Transakcja {
                tytul: "Płatność BLIK 25.11.2026 Nr transakcji 11111111111 www.pyszne.pl".into(),
                ..z_numerem("4", -4500, "AB SP. Z O.O.")
            },
            Transakcja {
                tytul: "Czynsz listopad".into(),
                ..z_numerem("5", -2000, "ORLEN STACJA NR 4141 KRAKOW")
            },
        ];
        budzet.wczytaj_wyciag(&wyciag(Bank::Ing, transakcje), "a", Czas(1));
        let kategorie: Vec<&str> = budzet
            .wpisy()
            .iter()
            .map(|z| z.wpis.kategoria.as_str())
            .collect();
        assert_eq!(
            kategorie,
            vec!["Wypłata", "Dom", "Bez kategorii", "Jedzenie", "Transport"]
        );
    }

    fn id_z_kwota(budzet: &Budzet, kwota_zl: i64) -> String {
        let zapisany = budzet
            .wpisy()
            .iter()
            .find(|z| z.wpis.kwota_zl == kwota_zl)
            .unwrap();
        zapisany.id.clone()
    }

    fn wpis_o_id<'a>(budzet: &'a Budzet, id: &str) -> &'a ZapisanyWpis {
        budzet.wpisy().iter().find(|z| z.id == id).unwrap()
    }

    #[test]
    fn kategoria_zmieniona_na_wpisie_z_wyciagu_trafia_do_kolejnego_wyciagu() {
        let mut budzet = bez("pc");
        let pierwszy = vec![z_numerem("1", -3999, "PHU COŚ TAM 12")];
        budzet.wczytaj_wyciag(&wyciag(Bank::Ing, pierwszy), "a", Czas(1));
        let id = id_z_kwota(&budzet, -40);
        budzet.zmien_kategorie(&id, "Kawiarnie", Czas(2));
        let drugi = vec![z_numerem("2", -1000, "PHU COŚ TAM 12")];
        budzet.wczytaj_wyciag(&wyciag(Bank::Ing, drugi), "b", Czas(3));
        let nowy = id_z_kwota(&budzet, -10);
        assert_eq!(wpis_o_id(&budzet, &nowy).wpis.kategoria, "Kawiarnie");
    }

    #[test]
    fn kategoria_zmieniona_po_zmianie_nazwy_trafia_do_kolejnego_wyciagu() {
        let mut budzet = bez("pc");
        let pierwszy = vec![z_numerem("1", -3999, "PHU COŚ TAM 12")];
        budzet.wczytaj_wyciag(&wyciag(Bank::Ing, pierwszy), "a", Czas(1));
        let id = id_z_kwota(&budzet, -40);
        budzet.zmien_nazwe(&id, "U Zdzicha", Czas(2));
        budzet.zmien_kategorie(&id, "Kawiarnie", Czas(3));
        let drugi = vec![z_numerem("2", -1000, "PHU COŚ TAM 12")];
        budzet.wczytaj_wyciag(&wyciag(Bank::Ing, drugi), "b", Czas(4));
        let nowy = wpis_o_id(&budzet, &id_z_kwota(&budzet, -10));
        assert_eq!(nowy.wpis.nazwa, "U Zdzicha");
        assert_eq!(nowy.wpis.kategoria, "Kawiarnie");
    }

    // --- data, notatka, znacznik ---

    #[test]
    fn wpis_ma_date_transakcji_notatke_z_opisem_i_kwota_oraz_znacznik_wyciagu() {
        let mut budzet = bez("pc");
        let zakupy = Transakcja {
            data: Data::new(2026, 11, 3),
            tytul: "Płatność BLIK 25.11.2026 Nr transakcji 11111111111".into(),
            ..z_numerem("202611250000000001", -3999, "ZABKA ZA123 K.1 WROCLAW")
        };
        let wyplata = Transakcja {
            tytul: "Wynagrodzenie za październik".into(),
            ..z_numerem("202611100000000002", 500000, "FIRMA KRZAK SP. Z O.O.")
        };
        let (_, wynik) =
            budzet.wczytaj_wyciag(&wyciag(Bank::Ing, vec![zakupy, wyplata]), "a", Czas(1));
        let wpisy = budzet.wpisy();
        assert_eq!(wpisy[0].wpis.data, Data::new(2026, 11, 3));
        assert_eq!(
            wpisy[0].notatka.as_deref(),
            Some(
                "ZABKA ZA123 K.1 WROCLAW · Płatność BLIK 25.11.2026 Nr transakcji 11111111111 · −39,99 zł"
            )
        );
        assert_eq!(
            wpisy[1].notatka.as_deref(),
            Some("FIRMA KRZAK SP. Z O.O. · Wynagrodzenie za październik · +5000,00 zł")
        );
        assert_eq!(wpisy[1].wpis.kwota_zl, 5000);
        for wpis in wpisy {
            assert_eq!(wpis.wyciag.as_deref(), Some(wynik.id_wyciagu.as_str()));
        }
    }

    #[test]
    fn notatka_bez_pustych_czesci() {
        let mut budzet = bez("pc");
        let grosze = Transakcja {
            tytul: "".into(),
            ..z_numerem("1", -105, "Kiosk")
        };
        budzet.wczytaj_wyciag(&wyciag(Bank::Ing, vec![grosze]), "a", Czas(1));
        assert_eq!(
            budzet.wpisy()[0].notatka.as_deref(),
            Some("Kiosk · −1,05 zł")
        );
    }

    #[test]
    fn surowa_nazwa_to_poczatek_notatki() {
        assert_eq!(
            surowa_nazwa("ZABKA ZA123 K.1 WROCLAW · Płatność kartą · −39,99 zł"),
            "ZABKA ZA123 K.1 WROCLAW"
        );
        assert_eq!(surowa_nazwa("ręczna notatka"), "ręczna notatka");
    }

    const OPIS: &str = "ZABKA ZA123 K.1 WROCLAW · Płatność kartą · −39,99 zł";

    #[test]
    fn komentarz_nad_opisem_z_banku() {
        assert_eq!(komentarz_z_notatki(OPIS, true), None);
        assert_eq!(
            komentarz_z_notatki(&format!("na weekend\n{OPIS}"), true),
            Some("na weekend")
        );
        assert_eq!(komentarz_z_notatki("na weekend", false), Some("na weekend"));
    }

    #[test]
    fn nowy_komentarz_nie_zmienia_opisu_z_banku() {
        assert_eq!(
            notatka_z_komentarzem(Some(OPIS), true, Some(" na weekend ")),
            Some(format!("na weekend\n{OPIS}"))
        );
        assert_eq!(
            notatka_z_komentarzem(Some(&format!("stary\n{OPIS}")), true, Some("nowy")),
            Some(format!("nowy\n{OPIS}"))
        );
        assert_eq!(
            notatka_z_komentarzem(Some(&format!("stary\n{OPIS}")), true, None),
            Some(OPIS.to_string())
        );
        assert_eq!(
            notatka_z_komentarzem(Some("stary"), false, Some("nowy")),
            Some("nowy".to_string())
        );
        assert_eq!(
            notatka_z_komentarzem(Some("stary"), false, Some("  ")),
            None
        );
    }

    #[test]
    fn surowa_nazwa_z_opisu_banku_pod_komentarzem() {
        assert_eq!(
            surowa_nazwa(
                "zakupy · na weekend\nZABKA ZA123 K.1 WROCLAW · Płatność kartą · −39,99 zł"
            ),
            "ZABKA ZA123 K.1 WROCLAW"
        );
    }

    // --- id wpisów ---

    fn id_wpisow(budzet: &Budzet) -> Vec<String> {
        budzet.wpisy().iter().map(|z| z.id.clone()).collect()
    }

    #[test]
    fn id_wpisu_z_ing_to_numer_transakcji() {
        let mut budzet = bez("pc");
        let transakcje = vec![z_numerem("202611250000000001", -3999, "ZABKA")];
        budzet.wczytaj_wyciag(&wyciag(Bank::Ing, transakcje), "a", Czas(1));
        assert_eq!(id_wpisow(&budzet), vec!["ing-202611250000000001"]);
    }

    #[test]
    fn id_bez_numeru_takie_samo_na_kazdym_urzadzeniu_i_bez_spacji() {
        let transakcje = vec![
            transakcja(-1050, "Piekarnia Pod Lipą", "Card Payment"),
            transakcja(-1200, "Kawiarnia Ziarno", "Card Payment"),
        ];
        let mut pc = bez("pc");
        let mut telefon = bez("telefon");
        pc.wczytaj_wyciag(&wyciag(Bank::Revolut, transakcje.clone()), "a", Czas(1));
        telefon.wczytaj_wyciag(&wyciag(Bank::Revolut, transakcje), "b", Czas(99));
        let ids = id_wpisow(&pc);
        assert_eq!(ids, id_wpisow(&telefon));
        assert_ne!(ids[0], ids[1]);
        for id in &ids {
            assert!(id.starts_with("revolut-"), "{id}");
            assert!(!id.contains([' ', '"', '\n']), "{id}");
        }
    }

    #[test]
    fn dwie_identyczne_transakcje_w_jednym_pliku_to_dwa_wpisy() {
        let kawa = transakcja(-1200, "Kawiarnia Ziarno", "Card Payment");
        let mut budzet = bez("pc");
        let (_, wynik) = budzet.wczytaj_wyciag(
            &wyciag(Bank::Revolut, vec![kawa.clone(), kawa]),
            "a",
            Czas(1),
        );
        assert_eq!(wynik.dodane, 2);
        let ids = id_wpisow(&budzet);
        assert_ne!(ids[0], ids[1]);
    }

    #[test]
    fn nachodzace_pliki_z_dwoch_urzadzen_daja_jeden_wpis_na_transakcje() {
        let kawa = transakcja(-1200, "Kawiarnia Ziarno", "Card Payment");
        let chleb = Transakcja {
            data: Data::new(2026, 11, 20),
            ..transakcja(-500, "Piekarnia", "Card Payment")
        };
        let obiad = Transakcja {
            data: Data::new(2026, 11, 27),
            ..transakcja(-4000, "Bar Mleczny", "Card Payment")
        };
        let mut pc = bez("pc");
        let mut telefon = bez("telefon");
        let (z_pc, _) = pc.wczytaj_wyciag(
            &wyciag(Bank::Revolut, vec![chleb, kawa.clone(), kawa.clone()]),
            "a",
            Czas(1),
        );
        let (z_telefonu, _) = telefon.wczytaj_wyciag(
            &wyciag(Bank::Revolut, vec![kawa.clone(), kawa, obiad]),
            "b",
            Czas(1),
        );
        let razem = Budzet::nowy(
            "laptop",
            vec![
                PlikUrzadzenia {
                    urzadzenie: "pc".into(),
                    zmiany: z_pc,
                },
                PlikUrzadzenia {
                    urzadzenie: "telefon".into(),
                    zmiany: z_telefonu,
                },
            ],
        );
        assert_eq!(kwoty(&razem), vec![-5, -12, -12, -40]);
    }

    // --- już były ---

    #[test]
    fn wpisow_ktore_juz_sa_nie_nadpisuje_i_liczy_je_osobno() {
        let mut budzet = bez("pc");
        let transakcje = vec![
            z_numerem("1", -3999, "ZABKA ZA123 K.1 WROCLAW"),
            z_numerem("2", -1000, "KIOSK"),
        ];
        budzet.wczytaj_wyciag(&wyciag(Bank::Ing, transakcje.clone()), "a", Czas(1));
        budzet.zmien_kategorie("ing-1", "Kawiarnie", Czas(2));
        let nowa = z_numerem("3", -500, "PIEKARNIA");
        let mut dluzszy = transakcje;
        dluzszy.push(nowa);
        let (zmiany, wynik) = budzet.wczytaj_wyciag(&wyciag(Bank::Ing, dluzszy), "b", Czas(3));
        assert_eq!((wynik.dodane, wynik.juz_byly), (1, 2));
        assert_eq!(budzet.wpisy()[0].wpis.kategoria, "Kawiarnie");
        let nowe_wpisy = zmiany
            .iter()
            .filter(|z| matches!(z, Zmiana::Wpis { .. }))
            .count();
        assert_eq!(nowe_wpisy, 1);
    }

    #[test]
    fn ten_sam_plik_drugi_raz_niczego_nie_dodaje() {
        let mut budzet = bez("pc");
        let w = wyciag(Bank::Ing, vec![z_numerem("1", -3999, "ZABKA")]);
        let (_, pierwszy) = budzet.wczytaj_wyciag(&w, "a.csv", Czas(1));
        let (_, drugi) = budzet.wczytaj_wyciag(&w, "a.csv", Czas(2));
        assert_eq!((drugi.dodane, drugi.juz_byly), (0, 1));
        assert_eq!(pierwszy.id_wyciagu, drugi.id_wyciagu);
        // Wyciąg dalej liczy się jako wczytany z jednym wpisem.
        assert_eq!(budzet.wyciagi().len(), 1);
        assert_eq!(budzet.wyciagi()[0].liczba_wpisow, 1);
    }

    // --- wyciąg ---

    #[test]
    fn wyciag_ma_stale_id_bez_spacji_nazwe_pliku_okres_i_liczbe_dodanych() {
        let transakcje = vec![
            z_numerem("1", -3999, "ZABKA"),
            Transakcja {
                zaksiegowana: false,
                ..z_numerem("2", -100, "LIDL")
            },
        ];
        let mut pc = bez("pc");
        let mut telefon = bez("telefon");
        let (zmiany, wynik) =
            pc.wczytaj_wyciag(&wyciag(Bank::Ing, transakcje.clone()), "Lista.csv", Czas(1));
        let (_, z_telefonu) =
            telefon.wczytaj_wyciag(&wyciag(Bank::Ing, transakcje), "inna.csv", Czas(50));
        assert_eq!(wynik.id_wyciagu, z_telefonu.id_wyciagu);
        assert!(wynik.id_wyciagu.starts_with("ing-"), "{}", wynik.id_wyciagu);
        assert!(!wynik.id_wyciagu.contains(' '));
        let ostatnia = zmiany.last().expect("zmiana wyciągu");
        let Zmiana::Wyciag { wyciag, .. } = ostatnia else {
            panic!("{ostatnia:?}");
        };
        assert_eq!(
            *wyciag,
            WczytanyWyciag {
                id: wynik.id_wyciagu.clone(),
                bank: Bank::Ing,
                pierwszy_dzien: Data::new(2026, 11, 1),
                ostatni_dzien: Data::new(2026, 11, 28),
                plik: "Lista.csv".into(),
                liczba_wpisow: 1,
            }
        );
    }

    #[test]
    fn inna_zawartosc_tego_samego_okresu_to_inny_wyciag() {
        let mut budzet = bez("pc");
        let (_, a) = budzet.wczytaj_wyciag(
            &wyciag(Bank::Ing, vec![z_numerem("1", -3999, "ZABKA")]),
            "a",
            Czas(1),
        );
        let (_, b) = budzet.wczytaj_wyciag(
            &wyciag(Bank::Ing, vec![z_numerem("2", -3999, "ZABKA")]),
            "a",
            Czas(2),
        );
        assert_ne!(a.id_wyciagu, b.id_wyciagu);
    }

    // --- cofnięcie ---

    #[test]
    fn cofniecie_usuwa_wpisy_tego_wyciagu_i_zostawia_inne() {
        let mut budzet = bez("pc");
        budzet.dodaj_wpis(
            Wpis {
                kwota_zl: -10,
                nazwa: "ręczny".into(),
                kategoria: "Jedzenie".into(),
                data: Data::new(2026, 11, 2),
            },
            Czas(1),
        );
        let (_, starszy) = budzet.wczytaj_wyciag(
            &wyciag(Bank::Ing, vec![z_numerem("1", -100, "STARY")]),
            "a",
            Czas(2),
        );
        let (_, nowszy) = budzet.wczytaj_wyciag(
            &wyciag(
                Bank::Ing,
                vec![z_numerem("1", -100, "STARY"), z_numerem("2", -200, "NOWY")],
            ),
            "b",
            Czas(3),
        );
        // Wpis poprawiony przez użytkownika też należy do wyciągu.
        budzet.zmien_kategorie("ing-2", "Dom", Czas(4));
        let zmiany = budzet.cofnij_wyciag(&nowszy.id_wyciagu, Czas(5));
        assert_eq!(nazwy(&budzet), vec!["ręczny", "Stary"]);
        assert!(zmiany.contains(&Zmiana::Usuniecie {
            id: "ing-2".into(),
            czas: Czas(5)
        }));
        let wycofany = budzet
            .wyciagi()
            .iter()
            .find(|w| w.id == nowszy.id_wyciagu)
            .expect("wyciąg zostaje w danych");
        assert_eq!(wycofany.liczba_wpisow, 0);
        let starszy_zostal = budzet
            .wyciagi()
            .iter()
            .find(|w| w.id == starszy.id_wyciagu)
            .expect("starszy wyciąg");
        assert_eq!(starszy_zostal.liczba_wpisow, 1);
    }

    #[test]
    fn po_cofnieciu_ponowne_wczytanie_przywraca_wpisy() {
        let mut budzet = bez("pc");
        let w = wyciag(Bank::Ing, vec![z_numerem("1", -3999, "ZABKA")]);
        let (_, wynik) = budzet.wczytaj_wyciag(&w, "a", Czas(1));
        budzet.cofnij_wyciag(&wynik.id_wyciagu, Czas(2));
        assert!(budzet.wpisy().is_empty());
        let (_, ponownie) = budzet.wczytaj_wyciag(&w, "a", Czas(3));
        assert_eq!(ponownie.dodane, 1);
        assert_eq!(nazwy(&budzet), vec!["Zabka"]);
        assert_eq!(budzet.wyciagi()[0].liczba_wpisow, 1);
    }

    // --- usunięcie pojedynczego wpisu ---

    #[test]
    fn usuniety_wpis_nie_wraca_z_nachodzacego_wyciagu() {
        let mut budzet = bez("pc");
        budzet.wczytaj_wyciag(
            &wyciag(Bank::Ing, vec![z_numerem("1", -3999, "ZABKA")]),
            "a",
            Czas(1),
        );
        budzet.usun_wpis("ing-1", Czas(2)).expect("wpis z wyciągu");
        let (zmiany, wynik) = budzet.wczytaj_wyciag(
            &wyciag(
                Bank::Ing,
                vec![z_numerem("1", -3999, "ZABKA"), z_numerem("2", -200, "NOWY")],
            ),
            "b",
            Czas(3),
        );
        assert_eq!(nazwy(&budzet), vec!["Nowy"]);
        assert_eq!((wynik.dodane, wynik.juz_byly), (1, 1));
        assert!(
            !zmiany
                .iter()
                .any(|z| matches!(z, Zmiana::Wpis { id, .. } if id == "ing-1"))
        );
    }

    #[test]
    fn usuniete_zbiorczo_wpisy_z_banku_nie_wracaja_z_wyciagu() {
        let mut budzet = bez("pc");
        let w = wyciag(
            Bank::Ing,
            vec![z_numerem("1", -3999, "ZABKA"), z_numerem("2", -200, "NOWY")],
        );
        budzet.wczytaj_wyciag(&w, "a", Czas(1));
        budzet.usun_wpisy(&["ing-1".to_string(), "ing-2".to_string()], Czas(2));
        let (_, wynik) = budzet.wczytaj_wyciag(&w, "b", Czas(3));
        assert_eq!(wynik.dodane, 0);
        assert!(budzet.wpisy().is_empty());
    }

    #[test]
    fn usuniety_na_innym_urzadzeniu_tez_nie_wraca() {
        let mut telefon = bez("telefon");
        let w = wyciag(Bank::Ing, vec![z_numerem("1", -3999, "ZABKA")]);
        let mut zmiany = telefon.wczytaj_wyciag(&w, "a", Czas(1)).0;
        zmiany.extend(telefon.usun_wpis("ing-1", Czas(2)).expect("wpis").0);
        let mut laptop = Budzet::nowy(
            "laptop",
            vec![PlikUrzadzenia {
                urzadzenie: "telefon".into(),
                zmiany,
            }],
        );
        let (_, wynik) = laptop.wczytaj_wyciag(&w, "a", Czas(3));
        assert_eq!(wynik.dodane, 0);
        assert!(laptop.wpisy().is_empty());
    }

    #[test]
    fn po_cofnieciu_usuniecia_wpis_jest_raz_i_wyciag_go_nie_dubluje() {
        let mut budzet = bez("pc");
        let w = wyciag(Bank::Ing, vec![z_numerem("1", -3999, "ZABKA")]);
        budzet.wczytaj_wyciag(&w, "a", Czas(1));
        let (_, usuniety) = budzet.usun_wpis("ing-1", Czas(2)).expect("wpis");
        budzet.przywroc_wpisy(&[usuniety], Czas(3));
        let (_, wynik) = budzet.wczytaj_wyciag(&w, "a", Czas(4));
        assert_eq!(wynik.dodane, 0);
        assert_eq!(nazwy(&budzet), vec!["Zabka"]);
    }

    #[test]
    fn cofniecie_wyciagu_i_ponowne_wczytanie_nie_przywraca_usunietego_pojedynczo() {
        let mut budzet = bez("pc");
        let w = wyciag(
            Bank::Ing,
            vec![z_numerem("1", -3999, "ZABKA"), z_numerem("2", -200, "NOWY")],
        );
        let (_, wynik) = budzet.wczytaj_wyciag(&w, "a", Czas(1));
        budzet.usun_wpis("ing-1", Czas(2)).expect("wpis");
        budzet.cofnij_wyciag(&wynik.id_wyciagu, Czas(3));
        assert!(budzet.wpisy().is_empty());
        let (_, ponownie) = budzet.wczytaj_wyciag(&w, "a", Czas(4));
        assert_eq!(ponownie.dodane, 1);
        assert_eq!(nazwy(&budzet), vec!["Nowy"]);
    }

    #[test]
    fn cofniecie_nieznanego_wyciagu_nic_nie_robi() {
        let mut budzet = bez("pc");
        assert!(budzet.cofnij_wyciag("ing-x", Czas(1)).is_empty());
    }

    // --- przykładowe pliki ---

    #[test]
    fn przykladowy_plik_ing() {
        let przyklad = przyklad_albo_pomin!("ing.csv");
        let odczytany = odczytaj_wyciag(&przyklad).expect("ING");
        let mut budzet = bez("pc");
        let (_, wynik) = budzet.wczytaj_wyciag(&odczytany, "ing.csv", Czas(1));
        assert_eq!(
            (
                wynik.dodane,
                wynik.w_toku,
                wynik.inna_waluta,
                wynik.wlasne_przelewy
            ),
            (3, 2, 0, 3)
        );
        let wpisy: Vec<(&str, i64)> = budzet
            .wpisy()
            .iter()
            .map(|ZapisanyWpis { wpis, .. }| (wpis.nazwa.as_str(), wpis.kwota_zl))
            .collect();
        assert_eq!(
            wpisy,
            vec![
                ("Żabka", -23),
                ("Firma Krzak", 5000),
                ("Ing Bank Śląski", 3)
            ]
        );
        assert_eq!(budzet.wpisy()[0].id, "ing-202611250000000001");
    }

    #[test]
    fn przykladowy_plik_revoluta() {
        let przyklad = przyklad_albo_pomin!("revolut.csv");
        let odczytany = odczytaj_wyciag(&przyklad).expect("Revolut");
        let mut budzet = bez("pc");
        let (_, wynik) = budzet.wczytaj_wyciag(&odczytany, "revolut.csv", Czas(1));
        assert_eq!(
            (
                wynik.dodane,
                wynik.w_toku,
                wynik.inna_waluta,
                wynik.wlasne_przelewy
            ),
            (2, 1, 1, 3)
        );
        let wpisy: Vec<(&str, i64)> = budzet
            .wpisy()
            .iter()
            .map(|z| (z.wpis.nazwa.as_str(), z.wpis.kwota_zl))
            .collect();
        // Kwota Revoluta po odjęciu opłaty: −10,00 − 0,50.
        assert_eq!(
            wpisy,
            vec![("Piekarnia Pod Lipą", -11), ("Jan Testowy", 1200)]
        );
    }

    /// Prawdziwe wyciągi z `prywatne/wyciagi/` (poza gitem): drukuje tylko liczby.
    /// `./zbuduj testuj --ignored prawdziwe_wyciagi -- --nocapture`
    #[test]
    #[ignore]
    fn prawdziwe_wyciagi() {
        let mut sciezki: Vec<_> = std::fs::read_dir("prywatne/wyciagi")
            .expect("folder prywatne/wyciagi")
            .map(|wpis| wpis.expect("wpis folderu").path())
            .collect();
        sciezki.sort();
        let mut budzet = bez("pc");
        for (numer, sciezka) in sciezki.iter().enumerate() {
            let bajty = std::fs::read(sciezka).expect("odczyt");
            let odczytany = odczytaj_wyciag(&bajty).expect("wyciąg");
            let (_, w) = budzet.wczytaj_wyciag(&odczytany, "plik", Czas(numer as i64 * 10));
            println!(
                "plik {numer}: {} transakcji {} · dodane {} · już były {} · w toku {} · inna waluta {} · własne {}",
                odczytany.bank.nazwa(),
                odczytany.transakcje.len(),
                w.dodane,
                w.juz_byly,
                w.w_toku,
                w.inna_waluta,
                w.wlasne_przelewy
            );
        }
        let wszystkie = budzet.wpisy().len();
        let bez_kategorii = budzet
            .wpisy()
            .iter()
            .filter(|z| z.wpis.kategoria == crate::kategorie::BEZ_KATEGORII)
            .count();
        let ids: HashSet<&str> = budzet.wpisy().iter().map(|z| z.id.as_str()).collect();
        println!(
            "wpisy {wszystkie}, różne id {}, bez kategorii {bez_kategorii}",
            ids.len()
        );
        // Tylko sieciówki ze stałej listy – bez danych osób.
        const SIECIOWKI: &[&str] = &[
            "zabka",
            "biedronka",
            "lidl",
            "orlen",
            "allegro",
            "rossmann",
            "pepco",
            "kaufland",
            "auchan",
            "carrefour",
            "netto",
            "dino",
            "stokrotka",
            "lewiatan",
            "mcdonald",
            "kfc",
            "uber",
            "bolt",
            "shell",
            "ikea",
            "castorama",
            "empik",
            "hebe",
            "spotify",
            "netflix",
            "google",
            "apple",
            "amazon",
            "temu",
            "zalando",
            "inpost",
            "pkp",
            "jakdojade",
            "action",
            "jmp",
            "aldi",
            "media",
            "decathlon",
            "circle",
            "leroy",
            "eurocash",
            "intermarche",
            "polomarket",
            "freshmarket",
            "spar",
            "ziko",
            "doz",
            "superpharm",
            "starbucks",
            "costa",
            "pyszne",
            "glovo",
            "wolt",
            "olx",
            "vinted",
            "aliexpress",
        ];
        let mut sieciowki: HashMap<String, usize> = HashMap::new();
        for zapisany in budzet.wpisy() {
            let klucz = crate::kategorie::bez_polskich_liter(&zapisany.wpis.nazwa.to_lowercase());
            if klucz
                .split(|z: char| !z.is_alphanumeric())
                .any(|slowo| SIECIOWKI.contains(&slowo))
            {
                *sieciowki.entry(zapisany.wpis.nazwa.clone()).or_default() += 1;
            }
        }
        let mut sieciowki: Vec<_> = sieciowki.into_iter().collect();
        sieciowki.sort();
        println!("sieciówki: {sieciowki:?}");
    }
}
