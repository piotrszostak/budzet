//! Przeglądanie folderów w aplikacji (Android nie ma okna wyboru folderu w Dioxusie).

use std::path::Path;

/// Nazwy podfolderów, bez ukrytych (z kropką na początku), alfabetycznie bez wielkości liter.
/// Folder nieczytelny albo nieistniejący = pusta lista.
pub fn podfoldery(folder: &Path) -> Vec<String> {
    let Ok(pozycje) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut nazwy: Vec<String> = pozycje
        .filter_map(Result::ok)
        .filter(|pozycja| pozycja.path().is_dir())
        .filter_map(|pozycja| pozycja.file_name().into_string().ok())
        .filter(|nazwa| !nazwa.starts_with('.'))
        .collect();
    nazwy.sort_by_key(|nazwa| nazwa.to_lowercase());
    nazwy
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn podfoldery_bez_ukrytych_i_plikow_alfabetycznie() {
        let folder = std::env::temp_dir().join(format!("budzet-foldery-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        for nazwa in ["Syncthing", "Download", ".ukryty", "budzet", "Zdjęcia"] {
            fs::create_dir_all(folder.join(nazwa)).unwrap();
        }
        fs::write(folder.join("plik.txt"), "x").unwrap();
        assert_eq!(
            podfoldery(&folder),
            vec!["budzet", "Download", "Syncthing", "Zdjęcia"]
        );
        assert!(podfoldery(&folder.join("nie-ma")).is_empty());
        fs::remove_dir_all(&folder).unwrap();
    }
}
