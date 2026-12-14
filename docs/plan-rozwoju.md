# Plan rozwoju

Kolejność i stan zadań prowadzi tablica zadań (adres w `CLAUDE.md`); tu zostają szczegóły i tło. Co dalej, w kolejności. Ustalenia i odrzucone warianty – `docs/decyzje.md`; rzeczy do sprawdzenia na telefonie – `docs/znane-problemy.md`.

Plan „Teraz” z 2026-11-30 (ciemny motyw, logo, ekrany Limity · Wpisy · Podsumowanie, duble, „Usuń”, zaznaczanie, własne kategorie) zrobiony do 2026-12-06; szczegóły w `docs/decyzje.md` i w historii gita. `_prototyp/ikona/` do usunięcia po zgodzie użytkownika (karta k18).

## Duble: porównywanie nazw (karta k6)

   - Pomysł z Actual Budget (2026-12-01): porównywanie nazw. Dziś para to tylko data ±2 dni i kwota ±2 zł, więc dwa wydatki po ok. 40 zł w różnych sklepach dają fałszywą parę. Wybór: nazwa tylko rozstrzyga, gdy kandydatów jest kilku („biedra” wygrywa z „Orlen” przy „Biedronka”), albo niepasująca nazwa wyklucza parę. Ryzyko drugiego: ręczne nazwy bywają ogólne („zakupy”) i para by przepadła.
   - Testy brzegowe przed kodem (wzór z Beancount): dokładnie 2 dni i 3 dni różnicy, kwota różna o 2 zł i o 3 zł, przełom miesiąca, dwa identyczne wydatki jednego dnia (każdy ręczny w najwyżej jednej parze), wpływ kontra wydatek (nie para), para „Różne” nie wraca, dwa wpisy z wyciągów (nie para), dwa ręczne (nie para).

## Wyciągi z banku

- Krok 7: luki – „Brak wyciągu ING za …” (cofnięty wyciąg ma `liczba_wpisow = 0`). Pomysł do wypytania (2026-11-30): luka z łańcucha salda – saldo na początku nowego wyciągu minus pierwsza kwota musi równać się saldu na końcu poprzedniego. Wymaga eksportu ING z odznaczonym „Ukryj saldo po transakcji” (kolumna „Saldo po transakcji”); sprawdzone na prawdziwym wyciągu: saldo zgadza się we wszystkich parach wierszy, blokady też wchodzą do salda. Revolut ma kolumnę `Balance` (puste przy `PENDING`). Niesprawdzone: ciągłość między dwoma wyciągami, wpływ ukrytego Smart Savera.
- **Revolut: inne formaty eksportu – TSV, Excel, PDF** (pomysł 2026-11-29). Do wypytania: który format Revolut daje najprościej na telefonie. TSV to mała zmiana czytnika; Excel (.xlsx) wymaga nowej biblioteki; PDF wcześniej odrzucony dla ING (wyciąganie tekstu, psuje się przy zmianie wyglądu).
- Revolut: polski eksport nieobejrzany (kolumny zgadnięte).

## Później

- **Sieciówki – resztki** (zrobione 2026-12-06: lista sieciówek, tytuł przelewu, zmiana wstecz; „Bez kategorii” na zmyślonym ING 86% → 18%, szczegóły w `docs/decyzje.md`). Zostało: przelewy do ludzi; podpowiedź z podobnej nazwy – dopiero, gdy to nie wystarczy. Sprawdzić na prawdziwym wyciągu (`pomiar_kategorii`).
- Wpisy cykliczne jako „zaplanowane” (decyzja z 2026-11-28). Wzór ekranu do wypytania: lista „nadchodzące / zapłacone” w tym miesiącu z aplikacji Cashew.
- Ustawienia ⚙ (np. zmiana folderu budżetu, zmiana czcionki – dziś wbudowany Inter; do wypytania: z jakiej listy i czy osobno wielkość liter).
- Dioxus 0.7.11 po wydaniu.
