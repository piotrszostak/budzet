# Plan rozwoju

Co dalej, w kolejności. Ustalenia i odrzucone warianty – `docs/decyzje.md`; rzeczy do sprawdzenia na telefonie – `docs/znane-problemy.md`.

## Błędy (najpierw)

- **Efekty wizualne przy uruchamianiu aplikacji na telefonie** (nagranie z 2026-11-29): ok. 0,7 s biały ekran z domyślną zieloną ikoną Androida z szablonu dx (aplikacja nie ma własnej ikony) i mignięcie szarego paska stanu z białym ekranem. **Do decyzji:** własna ikona i ekran startowy (kolor tła, ikona) – to wygląd z szablonu dx, nie strony. Strona bez stylów przez jedną klatkę – poprawione 2026-11-29 (style wbudowane w stronę startową); tło strony ma kolor aplikacji od pierwszej klatki, więc białe mignięcie po stronie WebView powinno zniknąć – do sprawdzenia na telefonie. Potwierdzone na telefonie 2026-11-29: nie mruga.
- **„Udostępnij → Budżet”: brak kopii pliku w „Wyciągi/Wczytane”** (potwierdzone 2026-11-29 po poprawce „.txt”). Wyciąg się wczytuje (linijka `wyciag` z oryginalną nazwą pliku, pasek „nic nowego”), ale kopii nie ma nigdzie – ani „ (2)”, ani „.csv.txt”. Oryginalna nazwa w linijce znaczy: zapis kopii się nie udał (wtedy powinien być żółty komunikat u góry – zapytać) albo udał się, a przeniesienie zgubiło plik. Następny krok: `/naprawa` – komunikat z treścią błędu z Kotlina, odtworzenie przez `adb shell am start … UdostepnijActivity` przy włączonym ekranie.
- **Pole limitu dopisuje cyfry do starej kwoty zamiast ją zastąpić** (podejrzenie z danych 2026-11-29: Transport 500 → 22 500 → 55 522 500, Dom 1 500 → 21 500, Kawiarnie 100 → 2 100; stąd „W limitach zostało 55 565 635 zł”). Do potwierdzenia na telefonie; możliwa poprawka: zaznaczenie całej kwoty przy dotknięciu pola. Limity listopada do poprawienia ręcznie w aplikacji.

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
- Do decyzji: wyjąć `.gradle/` i `.kotlin/` z gita.
- Licencja przed publikacją na GitHubie.
