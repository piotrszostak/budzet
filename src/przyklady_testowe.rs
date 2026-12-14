//! Zmyślone wyciągi do testów leżą tylko na dysku, w `przyklady/wyciagi/` (poza gitem
//! i GitHubem – decyzja z 2026-11-30). Bez nich testy na plikach są pomijane z komunikatem,
//! a przy `BUDZET_WYMAGAJ_PRZYKLADOW` (ustawia `./zbuduj sprawdz`, czyli bramka) padają.
//! `BUDZET_PRZYKLADY` wskazuje inny folder z wyciągami (`zbuduj` w worktree podaje tu folder
//! z głównego katalogu repozytorium).

/// Bajty pliku `<folder przykładów>/<nazwa>`; gdy pliku nie ma, test kończy się od razu
/// albo – gdy bramka wymaga przykładów – pada.
macro_rules! przyklad_albo_pomin {
    ($nazwa:literal) => {{
        let folder = std::env::var_os("BUDZET_PRZYKLADY")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("przyklady/wyciagi")
            });
        match std::fs::read(folder.join($nazwa)) {
            Ok(bajty) => bajty,
            Err(_) if std::env::var_os("BUDZET_WYMAGAJ_PRZYKLADOW").is_some() => panic!(
                "brak przyklady/wyciagi/{} (w {}): bramka wymaga zmyślonych wyciągów, \
                 które leżą tylko na dysku, poza gitem",
                $nazwa,
                folder.display()
            ),
            Err(_) => {
                eprintln!(
                    "pominięty: brak przyklady/wyciagi/{} (pliki tylko na dysku)",
                    $nazwa
                );
                return;
            }
        }
    }};
}
