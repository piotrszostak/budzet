# Do sprawdzenia na telefonie

Rzeczy, których testy i zrzuty na komputerze nie pokażą. Potwierdzone usuwamy, nowe dopisujemy.

- Wpis z telefonu pojawia się na otwartej aplikacji na laptopie po kilku sekundach i odwrotnie (także po powrocie do aplikacji na telefonie).
- Drugi wpis z telefonu dopisuje się do istniejącego `telefon.txt` (nie nadpisuje go).
- Folder budżetu usunięty albo prawo do niego cofnięte w ustawieniach Androida → znów ekran wyboru folderu.
- Zapis: wpis z telefonu zostaje po zamknięciu aplikacji (także po usunięciu z ostatnich aplikacji).
- Panel nowego wpisu od dołu z klawiaturą; Enter („gotowe”) zapisuje.
- Edycja limitów na wąskim ekranie (pola, klawiatura numeryczna, „Zapisz”).
- Dotknięcie pola limitu (także w puste miejsce z lewej) zaznacza całą kwotę i wpisana ją zastępuje; drugie dotknięcie stawia kursor.
- APK ma uprawnienie INTERNET z szablonu dx, choć aplikacja nie łączy się z siecią.
- „Wstecz” w oknie wyboru pliku (panel „+”) wraca do aplikacji bez komunikatu.
- Udostępnij przy kilku zaznaczonych plikach: „Budżetu” nie ma na liście.
- Udostępnij → Budżet: kopia pliku z polskimi znakami w nazwie trafia do „Wyciągi/Wczytane” z tą samą nazwą (bez polskich znaków sprawdzone 2026-11-29: z folderu Syncthinga, przy otwartej aplikacji na laptopie i z Pobranych).
- Udostępnienie PDF-a albo innego pliku → ciemny pasek „To nie jest wyciąg…”, nic w „Wyciągi”.
- Udostępnienie przy zamkniętej aplikacji i przy aplikacji otwartej w tle (wraca to samo okno, nie drugie).
- Edycja wpisu linijką z zapisem: nowa kwota i komentarz po drugim przecinku; po ponownym otwarciu komentarz w linijce, opis z banku bez zmian (2026-12-01 sprawdzone tylko otwarcie okna – zapis zmieniłby prawdziwe dane).
- Zmiana kategorii wpisu z banku zmienia wszystkie wpisy z tą nazwą z banku, także z poprzednich miesięcy.
- Przyciemnienie wiersza przy dotknięciu – czy dobrze widoczne palcem (na zrzucie po dotknięciu wiersz zostaje lekko rozjaśniony, dopóki okno jest otwarte).
- Słupki przy 6 i więcej kategoriach – czy nazwy pod słupkami się mieszczą (2026-12-05 sprawdzone przy 4: mieszczą się).
- „Podsumowanie” w pasku zakładek mieści się na styk (zaznaczone, pogrubione); przy większej czcionce systemowej może się nie zmieścić.
- Przegląd dubli: „Ten sam” na telefonie (2026-12-05 sprawdzone pasek, panel bez przewijania, „Różne” z „Cofnij” i „Wstecz” chowające panel; „Ten sam” pominięte, bo połączyłoby prawdziwe wpisy).
- Panel „+”: przycisk „Zapisz” nad „Wczytaj wyciąg z banku” z otwartą klawiaturą – czy jest widoczny i zapisuje (2026-12-05 sprawdzone tylko na zrzutach; na telefonie dotknięcie „+” zablokował filtr uprawnień Claude'a). Szczegóły z „Największych wydatków” i komentarze na liście sprawdzone na telefonie tego dnia.
- Karty zatrzymane w pół drogi (z lewej brzeg ekranu Wpisy) po dotknięciu zakładki „Podsumowanie” i zaraz potem przesunięciu w pionie (2026-12-05, przez `adb shell input`; drugie dotknięcie zakładki je wyrównało). Sprawdzić palcem, czy zdarza się też przy zwykłym używaniu.
- Zaznaczanie: „Ten sam” dla zaznaczonej pary ręczny + z banku (przycisk zielony, połączenie, „Cofnij”) i wybór kategorii w panelu „Kategoria dla N wpisów” (2026-12-06 sprawdzone: przytrzymanie, dotknięcie kolejnego, „Wstecz”, zbiorcze „Usuń” z „Cofnij”, otwarcie i zamknięcie panelu kategorii, szary „Ten sam” dla dwóch ręcznych; reszta pominięta, bo zmieniłaby prawdziwe dane).
- „Wstecz” z szczegółów wydatku otwartych z panelu dnia, a potem drugie „Wstecz” – czy zamyka panel dnia, czy całą aplikację (podejrzenie z 2026-12-06: ten sam mechanizm, który przy zaznaczaniu zamykał aplikację; niesprawdzone).
- Własne kategorie (2026-12-06, tylko zrzuty na komputerze): przeciąganie palcem za uchwyt ≡ w „Edytuj kategorie” (czy lista nie przewija się zamiast tego); panel nowej kategorii z klawiaturą (czy siatka ikon i „Zapisz” są osiągalne); „Wstecz” z panelu kategorii nad listą wraca do listy, drugie zamyka listę. Plik w wersji 4 – stara wersja aplikacji na drugim urządzeniu go nie przeczyta, więc APK trzeba zaktualizować razem.
