//! Zmyślone wyciągi do testów leżą tylko na dysku, w `przyklady/wyciagi/` (poza gitem
//! i GitHubem – decyzja z 2026-11-30). Bez nich testy na plikach są pomijane z komunikatem.

/// Bajty pliku `przyklady/wyciagi/<nazwa>`; gdy pliku nie ma, test kończy się od razu.
macro_rules! przyklad_albo_pomin {
    ($nazwa:literal) => {
        match std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/przyklady/wyciagi/",
            $nazwa
        )) {
            Ok(bajty) => bajty,
            Err(_) => {
                eprintln!(
                    "pominięty: brak przyklady/wyciagi/{} (pliki tylko na dysku)",
                    $nazwa
                );
                return;
            }
        }
    };
}
