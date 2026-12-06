//! Pomiar: ile wpisów z przykładowych wyciągów trafia do „Bez kategorii” i dlaczego.
//! Uruchamiany ręcznie (`--ignored pomiar_kategorii`), wynik tylko na ekranie.

use crate::budzet::Budzet;
use crate::kategorie::BEZ_KATEGORII;
use crate::plik_danych::Czas;
use crate::wyciag::odczytaj_wyciag;

#[test]
#[ignore]
fn pomiar_kategorii() {
    for plik in ["ing-miesiac.csv", "revolut-miesiac.csv"] {
        let sciezka = format!("przyklady/wyciagi/{plik}");
        let Ok(bajty) = std::fs::read(&sciezka) else {
            println!("brak {sciezka}");
            continue;
        };
        let odczytany = odczytaj_wyciag(&bajty).expect("wyciąg");
        let mut budzet = Budzet::nowy("pc", vec![]);
        let (_, wynik) = budzet.wczytaj_wyciag(&odczytany, plik, Czas(1));
        let wpisy = budzet.wpisy();
        let bez = wpisy
            .iter()
            .filter(|zapisany| zapisany.wpis.kategoria == BEZ_KATEGORII)
            .count();
        println!(
            "== {plik}: dodane {}, bez kategorii {bez} ({}%), własne {}, w toku {}",
            wynik.dodane,
            bez * 100 / wpisy.len().max(1),
            wynik.wlasne_przelewy,
            wynik.w_toku
        );
        for zapisany in wpisy {
            println!(
                "{:<14} | {:<28} | {}",
                zapisany.wpis.kategoria,
                zapisany.wpis.nazwa,
                zapisany.notatka.as_deref().unwrap_or("")
            );
        }
    }
}
