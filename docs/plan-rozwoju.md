# Plan rozwoju

Co dalej, w kolejności. Ustalenia i odrzucone warianty – `docs/decyzje.md`; rzeczy do sprawdzenia na telefonie – `docs/znane-problemy.md`.

## Błędy (najpierw)

- **Limity listopada do poprawienia ręcznie w aplikacji** (Transport 55 522 500, Dom 21 500, Kawiarnie 2 100 – skutek błędu pola limitu, poprawionego 2026-11-29: dotknięcie pola zaznacza całą kwotę). Do sprawdzenia na telefonie (lista w `docs/znane-problemy.md`).

## Teraz (ustalone 2026-11-30, szczegóły w `docs/decyzje.md`; ciemny motyw oglądany najpierw)

1. Zrzuty także w ciemnym motywie – zrobione.
2. Logo – zrobione 2026-11-30, potwierdzone na telefonie; `_prototyp/ikona/` do usunięcia po zgodzie użytkownika.
2a. Przesuwanie między ekranami ok. 0,15 s – zrobione, w obie strony (sprawdzone na telefonie).
2b. Bez objaśnień wykresów; panel „+”: przykład „kwota, nazwa, komentarz”, trzecia część = komentarz – zrobione.
2c. Ekrany Limity · Wpisy · Podsumowanie, pasek z pastylkami, karty bez ramek – zrobione 2026-11-30.
3. Duble (krok 6 wyciągów): wykrywanie par i „Różne” zapisane w pliku – zrobione 2026-12-05 (logika i plik; ekran w punkcie 4).
   - Do karty przed budową (pomysł z Actual Budget, 2026-12-01): porównywanie nazw. Dziś para to tylko data ±2 dni i kwota ±2 zł, więc dwa wydatki po ok. 40 zł w różnych sklepach dają fałszywą parę. Wybór: nazwa tylko rozstrzyga, gdy kandydatów jest kilku („biedra” wygrywa z „Orlen” przy „Biedronka”), albo niepasująca nazwa wyklucza parę. Ryzyko drugiego: ręczne nazwy bywają ogólne („zakupy”) i para by przepadła.
   - Testy brzegowe przed kodem (wzór z Beancount): dokładnie 2 dni i 3 dni różnicy, kwota różna o 2 zł i o 3 zł, przełom miesiąca, dwa identyczne wydatki jednego dnia (każdy ręczny w najwyżej jednej parze), wpływ kontra wydatek (nie para), para „Różne” nie wraca, dwa wpisy z wyciągów (nie para), dwa ręczne (nie para).
4. Duble: pasek „N możliwe duble – przejrzyj”, panel po jednej parze, „Ten sam / Różne”, „Cofnij” – zrobione 2026-12-05.
5. „Usuń” w panelu wpisu, od razu z „Cofnij”; usunięty wpis z banku nie wraca z nachodzącego wyciągu – zrobione 2026-12-05.
6. Zaznaczanie jak w poczcie: przytrzymanie / kratki; pasek „✕ N zaznaczone · Usuń · Kategoria · Ten sam” – zrobione 2026-12-06.
7. Własne kategorie: dodawanie z wyboru, „Edytuj kategorie” (nazwa, 12 kolorów, 40 ikon), usuwanie z przeniesieniem wpisów i „Cofnij”, kolejność przeciąganiem – zrobione 2026-12-06 (plik w wersji 4).

## Wyciągi z banku

- Krok 7: luki – „Brak wyciągu ING za …” (cofnięty wyciąg ma `liczba_wpisow = 0`). Pomysł do wypytania (2026-11-30): luka z łańcucha salda – saldo na początku nowego wyciągu minus pierwsza kwota musi równać się saldu na końcu poprzedniego. Wymaga eksportu ING z odznaczonym „Ukryj saldo po transakcji” (kolumna „Saldo po transakcji”); sprawdzone na prawdziwym wyciągu: saldo zgadza się we wszystkich parach wierszy, blokady też wchodzą do salda. Revolut ma kolumnę `Balance` (puste przy `PENDING`). Niesprawdzone: ciągłość między dwoma wyciągami, wpływ ukrytego Smart Savera.
- **Revolut: inne formaty eksportu – TSV, Excel, PDF** (pomysł 2026-11-29). Do wypytania: który format Revolut daje najprościej na telefonie. TSV to mała zmiana czytnika; Excel (.xlsx) wymaga nowej biblioteki; PDF wcześniej odrzucony dla ING (wyciąganie tekstu, psuje się przy zmianie wyglądu).
- Revolut: polski eksport nieobejrzany (kolumny zgadnięte).

## Później

- **Sieciówki** (≈80% wpisów z ING to „Bez kategorii”) – do wypytania. Już działa: nazwa z banku jest upraszczana przed zgadywaniem („BIEDRONKA 1234 WROCŁAW” → „Biedronka”), a poprawka kategorii jest pamiętana dla uproszczonej nazwy, więc kolejna Biedronka z innym numerem dostaje ją sama. Do wyboru (pomysły z hledger, Actual, smart_importer, 2026-12-01):
  - więcej gotowych słów – lista sieciówek (sklepy, stacje, apteki, drogerie); najtańsze, działa od pierwszego wyciągu;
  - zmiana kategorii trafia też do wcześniejszych wpisów z tą samą uproszczoną nazwą (dziś – z tą samą surową nazwą z banku, decyzja z 2026-12-01), np. wszystkie Żabki naraz;
  - podpowiedź z podobnej nazwy w historii (np. pierwsze słowo jak w poprawionej nazwie) – dopiero, gdy dwa pierwsze nie wystarczą.
  - Najpierw policzyć na przykładowym wyciągu, skąd biorą się „Bez kategorii” (brak słowa, źle uproszczona nazwa, przelewy do ludzi).
- Wpisy cykliczne jako „zaplanowane” (decyzja z 2026-11-28). Wzór ekranu do wypytania: lista „nadchodzące / zapłacone” w tym miesiącu z aplikacji Cashew.
- Ustawienia ⚙ (np. zmiana folderu budżetu, zmiana czcionki – dziś wbudowany Inter; do wypytania: z jakiej listy i czy osobno wielkość liter).
- Dioxus 0.7.11 po wydaniu.
