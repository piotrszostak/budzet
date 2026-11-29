# Plan rozwoju

Co dalej, w kolejności. Ustalenia i odrzucone warianty – `docs/decyzje.md`; rzeczy do sprawdzenia na telefonie – `docs/znane-problemy.md`.

## Błędy (najpierw)

- **Limity listopada do poprawienia ręcznie w aplikacji** (Transport 55 522 500, Dom 21 500, Kawiarnie 2 100 – skutek błędu pola limitu, poprawionego 2026-11-29: dotknięcie pola zaznacza całą kwotę). Do sprawdzenia na telefonie (lista w `docs/znane-problemy.md`).

## Wyciągi z banku

- Krok 6: duble – pasek i pary „Ten sam / Różne” (wpis ręczny a transakcja z wyciągu).
- Krok 7: luki – „Brak wyciągu ING za …” (cofnięty wyciąg ma `liczba_wpisow = 0`).
- **Revolut: inne formaty eksportu – TSV, Excel, PDF** (pomysł 2026-11-29). Do wypytania: który format Revolut daje najprościej na telefonie. TSV to mała zmiana czytnika; Excel (.xlsx) wymaga nowej biblioteki; PDF wcześniej odrzucony dla ING (wyciąganie tekstu, psuje się przy zmianie wyglądu).
- Revolut: polski eksport nieobejrzany (kolumny zgadnięte).
- Pojedyncze usuwanie wpisów; usunięty wpis wróciłby z nachodzącego wyciągu – rozważyć przy dublach.

## Później

- Sieciówki w słowach kategorii (≈80% wpisów z ING to „Bez kategorii”) – podpowiedziane, bez odpowiedzi.
- Wpisy cykliczne jako „zaplanowane” (decyzja z 2026-11-28).
- Ustawienia ⚙ (np. zmiana folderu budżetu).
- Ciemny motyw – nieobejrzany.
- Ciemny pasek przykrywa dół otwartego panelu „+”, gdy plik przyjdzie przy otwartym panelu.
- Dioxus 0.7.11 po wydaniu.
- **Na koniec: własna ikona i animacja startu na telefonie** – ustalone 2026-11-29 (odręczne przekreślone „Z”, animacja „BudƵet”), czeka tylko wybór czcionki; szczegóły i prototypy w `_prototyp/ikona/USTALENIA.md` (poza gitem). Do tego czasu przy starcie biały ekran z robotem z szablonu dx.
