//! Wyciąg z banku zamieniony na listę transakcji, niezależnie od banku.
//! Czytniki: `wyciag_ing` (CSV „Lista transakcji”), `wyciag_revolut` (CSV z aplikacji).
//! Co z transakcji trafia do budżetu (zaokrąglenie, pomijanie, nazwy) – osobny krok.

use crate::data::Data;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bank {
    Ing,
    Revolut,
}

impl Bank {
    pub fn nazwa(self) -> &'static str {
        match self {
            Bank::Ing => "ING",
            Bank::Revolut => "Revolut",
        }
    }

    /// Nazwa w dopełniaczu do tekstów na ekranie („z Revoluta”; ING się nie odmienia).
    pub fn nazwa_dopelniacz(self) -> &'static str {
        match self {
            Bank::Ing => "ING",
            Bank::Revolut => "Revoluta",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transakcja {
    /// Numer nadany przez bank, jeśli plik go ma (ING: „Nr transakcji”); bez cudzysłowów i apostrofów.
    pub numer: Option<String>,
    /// Data transakcji (nie księgowania).
    pub data: Data,
    /// Kwota w groszach ze znakiem: wydatek ujemny, wpływ dodatni (u Revoluta już po odjęciu opłaty).
    pub kwota_gr: i64,
    /// Kod waluty, np. „PLN”.
    pub waluta: String,
    /// Kontrahent albo opis z banku, oczyszczony z nadmiarowych spacji (np. „ZABKA ZA123 K.1 WROCLAW”).
    pub kontrahent: String,
    /// Tytuł / szczegóły z banku (np. „Płatność zbliżeniowa BLIK Nr transakcji 123”).
    pub tytul: String,
    /// Rachunek, którego dotyczy wiersz (ING ma kilka w jednym pliku); pusty, gdy plik go nie podaje.
    pub konto: String,
    /// `false` – w toku (ING: blokada bez daty księgowania; Revolut: stan inny niż COMPLETED).
    pub zaksiegowana: bool,
    /// Przelew między własnymi kontami użytkownika (ING ↔ Revolut, ING Mobi ↔ Oszczędnościowe).
    pub wlasny_przelew: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OdczytanyWyciag {
    pub bank: Bank,
    /// Okres z nagłówka pliku, a gdy go nie ma – od najwcześniejszej do najpóźniejszej transakcji.
    pub od: Data,
    pub do_: Data,
    pub transakcje: Vec<Transakcja>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BladWyciagu {
    /// Plik nie jest wyciągiem żadnego obsługiwanego banku.
    NieznanyFormat,
    /// Plik rozpoznany, ale wiersz o tym numerze (od 1) nie daje się odczytać.
    BlednyWiersz { numer: usize },
    /// Rozpoznany plik bez żadnej transakcji.
    Pusty,
}

/// Rozpoznaje bank po zawartości pliku i odczytuje transakcje.
pub fn odczytaj_wyciag(bajty: &[u8]) -> Result<OdczytanyWyciag, BladWyciagu> {
    if let Some(wynik) = crate::wyciag_ing::odczytaj(bajty) {
        return wynik;
    }
    if let Some(wynik) = crate::wyciag_revolut::odczytaj(bajty) {
        return wynik;
    }
    Err(BladWyciagu::NieznanyFormat)
}
