# Plan rozwoju

Co dalej, w kolejności. Ustalenia i odrzucone warianty – `docs/decyzje.md`; rzeczy do sprawdzenia na telefonie – `docs/znane-problemy.md`.

## Błędy (najpierw)

- **Limity listopada do poprawienia ręcznie w aplikacji** (Transport 55 522 500, Dom 21 500, Kawiarnie 2 100 – skutek błędu pola limitu, poprawionego 2026-11-29: dotknięcie pola zaznacza całą kwotę). Do sprawdzenia na telefonie (lista w `docs/znane-problemy.md`).

## Teraz (ustalone 2026-11-30, szczegóły w `docs/decyzje.md`; ciemny motyw oglądany najpierw)

1. Zrzuty także w ciemnym motywie – zrobione.
2. Logo – zrobione 2026-11-30; czeka na obejrzenie ikony i ekranu startowego na telefonie, potem usunąć `_prototyp/ikona/`.
2a. Przesuwanie między ekranami ok. 0,15 s – zrobione (własne przesuwanie palcem); czeka na wypróbowanie na telefonie.
2b. Bez objaśnień wykresów; panel „+”: przykład „kwota, nazwa, komentarz”, trzecia część = komentarz – zrobione.
2c. Prototyp wyglądu i nazw ekranów (ciemny), potem wdrożenie wybranego.
3. Duble (krok 6 wyciągów): wykrywanie par i „Różne” zapisane w pliku.
4. Duble: pasek „N możliwe duble – przejrzyj”, panel po jednej parze, „Ten sam / Różne”, „Cofnij”.
5. „Usuń” w panelu wpisu, od razu z „Cofnij”; usunięty wpis z banku nie wraca z nachodzącego wyciągu.
6. Zaznaczanie jak w poczcie: przytrzymanie / kratki; pasek „✕ N zaznaczone · Usuń · Kategoria · Ten sam”.

## Wyciągi z banku

- Krok 7: luki – „Brak wyciągu ING za …” (cofnięty wyciąg ma `liczba_wpisow = 0`). Pomysł do wypytania (2026-11-30): luka z łańcucha salda – saldo na początku nowego wyciągu minus pierwsza kwota musi równać się saldu na końcu poprzedniego. Wymaga eksportu ING z odznaczonym „Ukryj saldo po transakcji” (kolumna „Saldo po transakcji”); sprawdzone na prawdziwym wyciągu: saldo zgadza się we wszystkich parach wierszy, blokady też wchodzą do salda. Revolut ma kolumnę `Balance` (puste przy `PENDING`). Niesprawdzone: ciągłość między dwoma wyciągami, wpływ ukrytego Smart Savera.
- **Revolut: inne formaty eksportu – TSV, Excel, PDF** (pomysł 2026-11-29). Do wypytania: który format Revolut daje najprościej na telefonie. TSV to mała zmiana czytnika; Excel (.xlsx) wymaga nowej biblioteki; PDF wcześniej odrzucony dla ING (wyciąganie tekstu, psuje się przy zmianie wyglądu).
- Revolut: polski eksport nieobejrzany (kolumny zgadnięte).

## Później

- Sieciówki w słowach kategorii (≈80% wpisów z ING to „Bez kategorii”) – podpowiedziane, bez odpowiedzi.
- Wpisy cykliczne jako „zaplanowane” (decyzja z 2026-11-28).
- Ustawienia ⚙ (np. zmiana folderu budżetu).
- Ciemny pasek przykrywa dół otwartego panelu „+”, gdy plik przyjdzie przy otwartym panelu.
- Dioxus 0.7.11 po wydaniu.
