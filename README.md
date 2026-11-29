# Budżet

Budżet domowy dla jednej osoby: natywne aplikacje na **Androida** i **Arch Linuksa**, napisane w Rust z [Dioxus](https://dioxuslabs.com/) 0.7. Dane leżą w plikach tekstowych w folderze, który wskazujesz sam, a między urządzeniami przenosi je [Syncthing](https://syncthing.net/). Bez serwera, kont i logowania.

<!-- Zrzut ekranu: telefon i komputer obok siebie -->

## Funkcje

- **Szybki wpis jedną linijką:** `39, biedra` (wydatek), `+6000, wypłata` (wpływ), `39, biedra, 12.11` (inna data). Kategoria zgaduje się z nazwy i uczy z poprawek.
- **Limity miesięczne** z paskiem tempa, **podsumowanie** („w limitach zostało…, ok. X zł dziennie”), **wykresy** i lista wpisów po dniach.
- **Wyciągi z banku (CSV):** ING („Lista transakcji”) i Revolut. Wczytanie przyciskiem w panelu „+”, przez wrzucenie pliku do podfolderu `Wyciągi` albo na telefonie przez „Udostępnij → Budżet”. Duplikaty z nachodzących wyciągów się nie dublują, cały wyciąg można cofnąć.

## Dane i prywatność

- Każde urządzenie pisze tylko do własnego pliku w folderze budżetu (np. `telefon.txt`), więc Syncthing nie tworzy konfliktów. Pliki są czytelnym tekstem z wersją formatu w pierwszej linijce; raz dziennie powstaje kopia w `Kopie/`.
- Na Androidzie folder wybiera się w systemowym oknie (SAF) – bez zgód na dostęp do wszystkich plików.
- Aplikacja nie łączy się z siecią. Narzędzia do budowania działają w kontenerze bez sieci, telemetria `dx` i narzędzi Androida jest wyłączona.

## Budowanie

W systemie potrzebne są tylko **Podman**, **webkit2gtk-4.1** i **xdotool**; Rust, `dx`, Java i Android SDK są w kontenerze (`narzedzia/Containerfile`).

```bash
./zbuduj pobierz            # pierwszy raz: zależności Rusta (z siecią)
./zbuduj uruchom            # aplikacja na Linuksie
./zbuduj android            # APK dla telefonu (wcześniej raz: android-pobierz-sdk, android-pobierz)
./zbuduj sprawdz            # formatowanie, clippy i wszystkie testy
```

`./zbuduj` bez argumentów wypisuje wszystkie komendy.

## Więcej

- `docs/decyzje.md` – decyzje projektowe i odrzucone warianty,
- `docs/plan-rozwoju.md` – co dalej,
- `docs/znane-problemy.md` – rzeczy do sprawdzenia na prawdziwym telefonie.

## Licencja

Jeszcze nie wybrana. Ikony w `src/ikony/` pochodzą z zestawu [Phosphor](https://phosphoricons.com/) (MIT).
