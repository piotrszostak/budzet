# Budżet

Budżet domowy dla jednej osoby: natywne aplikacje na **Androida** i **Arch Linuksa**, napisane w Rust z [Dioxus](https://dioxuslabs.com/) 0.7. Dane leżą w plikach tekstowych w folderze, który wskazujesz sam, a między urządzeniami przenosi je [Syncthing](https://syncthing.net/). Bez serwera, kont i logowania.

<p align="center">
  <img src="docs/zrzuty/telefon-szybki-wpis.png" width="240" alt="Telefon: szybki wpis „39, biedra, na weekend” z podpowiedzią kategorii">
  <img src="docs/zrzuty/telefon-wykres.png" width="240" alt="Telefon: Podsumowanie – wydatki według kategorii (pierścień) i kalendarz dni">
</p>
<p align="center">
  <img src="docs/zrzuty/komputer.png" width="740" alt="Komputer: wpisy po lewej, bilans i limity po prawej">
</p>

<sub>Zrzuty z danymi testowymi, robione automatycznie (`./zbuduj zrzut`).</sub>

## Cele

- **Wpis w kilka sekund.** Jedna linijka zamiast formularza; kategoria podpowiada się sama.
- **Widać, czy starczy do końca miesiąca.** Limity z kreską „gdzie powinieneś być dziś” i kwota na dzień.
- **Mniej przepisywania z banku.** Wyciąg CSV wczytuje się jednym ruchem, bez dubli.
- **Dane tylko u Ciebie.** Zwykłe pliki tekstowe, bez chmury, kont i sieci.

## Funkcje

- **Trzy ekrany, przesuwane palcem:** **Limity** (wpływy, wydatki i bilans z wykresem narastająco, „w limitach zostało…, ok. X zł dziennie”, paski kategorii z kreską tempa), **Wpisy** (lista po dniach) i **Podsumowanie** (wydatki według kategorii jako pierścień, paski albo słupki; kalendarz dzień po dniu – dotknięcie dnia pokazuje jego wydatki; największe wydatki). Na komputerze wpisy po lewej, reszta po prawej.
- **Szybki wpis jedną linijką:** `39, biedra` (wydatek), `+6000, wypłata` (wpływ), `39, biedra, na weekend` (z komentarzem), `39, biedra, 12.11` (inna data). Kategoria zgaduje się z nazwy i uczy z poprawek.
- **Edycja wpisu tą samą linijką:** dotknięcie wiersza otwiera okno z kwotą, nazwą i komentarzem, kategorią i datą.
- **Wyciągi z banku (CSV):** ING („Lista transakcji”) i Revolut. Wczytanie przyciskiem w panelu „+”, przez wrzucenie pliku do podfolderu `Wyciągi` albo na telefonie przez „Udostępnij → Budżet”. Duplikaty z nachodzących wyciągów się nie dublują, cały wyciąg można cofnąć. Nazwy z banku są upraszczane („ZABKA ZA123 K.1 …” → „Zabka”), a zmiana nazwy albo kategorii obejmuje wszystkie wpisy z tą nazwą z banku i zostaje zapamiętana na kolejne wyciągi.

## Dane i prywatność

- Każde urządzenie pisze tylko do własnego pliku w folderze budżetu (np. `telefon.txt`), więc Syncthing nie tworzy konfliktów. Pliki są czytelnym tekstem z wersją formatu w pierwszej linijce; raz dziennie powstaje kopia w `Kopie/`.
- Na Androidzie folder wybiera się w systemowym oknie (SAF) – bez zgód na dostęp do wszystkich plików.
- Aplikacja nie łączy się z siecią. Narzędzia do budowania działają w kontenerze bez sieci, telemetria `dx` i narzędzi Androida jest wyłączona.

## Roadmapa

- [x] Szybki wpis, kategorie, limity, podsumowanie, wykresy
- [x] Synchronizacja telefon ↔ laptop przez Syncthing
- [x] Wyciągi ING i Revolut: przycisk, folder `Wyciągi`, „Udostępnij → Budżet”, cofanie
- [x] Ekrany Limity · Wpisy · Podsumowanie, edycja wpisu linijką, wykres kategorii w trzech wersjach
- [x] Własna ikona i ekran startowy na telefonie
- [ ] Wyciągi: wykrywanie dubli (wpis ręczny a transakcja z banku) i luk („brak wyciągu za …”)
- [ ] Revolut: więcej formatów eksportu (TSV, Excel)
- [ ] Usuwanie pojedynczych wpisów
- [ ] Własne kategorie (dodawanie, nazwa, ikona, kolor)
- [ ] Lepsze kategorie dla transakcji z banku (sieciówki)
- [ ] Wpisy cykliczne jako „zaplanowane”
- [ ] Ustawienia (np. zmiana folderu budżetu), dopracowany ciemny motyw

Szczegóły i kolejność: `docs/plan-rozwoju.md`.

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
- `docs/znane-problemy.md` – rzeczy do sprawdzenia na prawdziwym telefonie.

## Licencja

[MIT](LICENSE). Ikony w `src/ikony/` pochodzą z zestawu [Phosphor](https://phosphoricons.com/) (też MIT). Wbudowana czcionka [Inter](https://rsms.me/inter/) 5.3.0 w `src/czcionki/` jest na licencji [SIL Open Font License 1.1](src/czcionki/LICENSE).
