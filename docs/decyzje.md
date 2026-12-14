# Decyzje

Format wpisu: **data – decyzja.** Powód. *Odrzucone:* inne opcje. Moje założenia (nie wybrane przez użytkownika) mają dopisek „(założenie)”.

## 2026-11-28 – wypytanie o projekt

- **Budżet domowy dla jednej osoby.** Najprostszy start, bez kont i logowania. *Odrzucone:* wspólny budżet domowników.
- **Natywne apki: minimum Android i Arch Linux, inne platformy później.** Wpis z telefonu ma być automatycznie widoczny na laptopie przez Syncthing. Strona w Firefoksie i w przeglądarce na Androidzie nie może sama zapisywać do folderu. *Odrzucone:* strona z przyciskiem „Synchronizuj”, laptop jako serwer.
- **Rust + Dioxus.** Wybór użytkownika. Ma być łatwe do zbudowania jedną komendą (`dx`), a do tego Rust. Sprawdzone w crates.io 2026-11-28: dioxus 0.7.10, dioxus-cli 0.7.11, MIT/Apache. *Odrzucone:* Flutter (rekomendowany jako najprostszy w budowaniu), Rust + Slint, egui, GPUI (nie działa na Androidzie), dwie osobne apki.
- **Dane w pliku w folderze Syncthinga, który wybierasz przy pierwszym starcie (zmiana w ustawieniach).** *Odrzucone:* stała ścieżka.
- **Łączenie zmian automatyczne, gdy apka jest otwarta: przy otwarciu, po wpisie i po zmianie pliku.** *Odrzucone:* praca w tle przy zamkniętej apce.
- **Konflikt (ten sam wpis zmieniony na dwóch urządzeniach): wygrywa późniejsza zmiana.** *Odrzucone:* pytanie o wersję.
- **Wydatki i wpływy, w złotych, bez groszy.** Przecinek oddziela kwotę od nazwy. *Odrzucone:* kilka walut, grosze z kropką albo przecinkiem.
- **Wpis to jedna linijka „kwota, nazwa”, np. „39, biedra”; „+6000, wypłata” to wpływ.** Data domyślnie dzisiejsza, opcjonalnie na końcu („39, biedra, 12.11”). Pod polem podgląd zgadniętej kategorii i daty do zmiany. *Odrzucone:* osobne pola kwoty i nazwy, kategoria decydująca o znaku.
- **Kategoria zgadywana z nazwy i ucząca się z poprawek; na start kilka gotowych słów.** Działa bez internetu. *Odrzucone:* tylko ręczne reguły, model AI w sieci.
- **Nieznana nazwa trafia do „Bez kategorii”.** *Odrzucone:* pytanie przy zapisie.
- **Gotowy, edytowalny zestaw kategorii.** *Odrzucone:* pusta lista.
- **Import CSV z tymi samymi liniami; miesiąc wybierany w oknie importu, wpisy bez dnia.** Linia „11.2026” w pliku ustawia miesiąc sama. Przy ponownym imporcie tego samego pliku pojawia się ostrzeżenie; import można cofnąć w całości. *Odrzucone:* miesiąc z nazwy pliku, import bez sprawdzania.
- **Ekran główny: bilans miesiąca, lista wpisów, przycisk „+”; zakładki Wpisy / Limity / Ustawienia.** *Odrzucone:* ekran główny z limitami.
- **Limity i wpisy od początku.** *Odrzucone:* najpierw same wpisy.
- **Limity ustawiane na każdy miesiąc; nowy miesiąc kopiuje limity z poprzedniego.** *Odrzucone:* stały limit, pusty nowy miesiąc.
- **Usunięcie od razu z paskiem „Cofnij”.** *Odrzucone:* okienko „Na pewno?”.
- **Bez wpisów cyklicznych w pierwszej wersji.**
- Apka po polsku, jasny i ciemny wygląd jak w systemie, dotknięcie wpisu otwiera edycję. (założenie)

## 2026-11-28 – narzędzia do budowania

- **Narzędzia do budowania (Rust, dx, Java, Android SDK i NDK) w kontenerze Podmana; w systemie tylko WebKitGTK i xdotool, potrzebne do uruchomienia apki.** System zostaje czysty, a narzędzia usuwa się jedną komendą. *Odrzucone:* instalacja w systemie, budowanie APK w GitHub Actions.
- **Nic nie wysyła danych bez wiedzy użytkownika.** Kontener z narzędziami domyślnie bez sieci; sieć tylko w komendach z „pobierz” w nazwie. Telemetria i samodzielne pobieranie narzędzi przez `dx` wyłączone; statystyki narzędzia `android` od Google (`--no-metrics`, `analytics.settings`, adresy wysyłki wskazujące donikąd) i wtyczki Androida w Gradle wyłączone; kolejki czyszczone. Wcześniej, przy pierwszych uruchomieniach z siecią, `dx` i `android` mogły już wysłać anonimowe statystyki. *Odrzucone:* tylko wyłącznik telemetrii, bez blokady sieci.
- **Każda komenda z siecią zapisuje, z czym się łączy** (zapytania DNS i nowe połączenia, raport w `~/.cache/budzet-narzedzia/logi/`). Pobrania obrazu bazowego Arch przez Podmana zapis nie obejmuje.

## 2026-11-28 – prototyp ekranu głównego

- **Szybki wpis: „+” wysuwa panel od dołu z polem jednej linijki i podglądem (kwota, kategoria ▾, data ▾); lista zostaje w tle przyciemniona; Enter zapisuje i zamyka panel.** Wszystko w zasięgu kciuka, a klawiatura zasłania tylko listę. *Odrzucone:* osobny pełny ekran wpisu z podpowiedziami ostatnich nazw, pole na górze listy zostające otwarte po zapisie.
- Nieznana nazwa: chip „Bez kategorii” wyróżniony obwódką; dotknięcie chipa kategorii zmienia kategorię. (założenie z prototypu)

## 2026-11-28 – pierwszy plaster: szybki wpis

- Data „dd.mm” późniejsza niż dziś oznacza zeszły rok („30.12” wpisane w listopadzie → grudzień zeszłego roku). (założenie)
- Błędne linijki nie zapisują się; pod polem komunikat, co poprawić (brak przecinka, zła kwota, grosze, zła data, za dużo przecinków). Kwota ujemna „-39” to błąd – wydatek to po prostu „39”. (założenie)
- Po zapisie wpisu z innego miesiąca ekran przełącza się na jego miesiąc; strzałki ‹ › zmieniają miesiąc. (założenie, z przeglądu kodu)
- Na Linuksie bez domyślnego menu Dioxusa „Window / Edit”. (założenie)
- ~~„Dziś” liczone w UTC: między północą a 1:00–2:00 czasu polskiego apka uważa, że jest jeszcze wczoraj.~~ – nieaktualne: od 2026-11-28 lokalna data przez `localtime_r` (niżej, „wypytanie o zapis do pliku”).
- Podgląd ekranów: wirtualny ekran w kontenerze (`./zbuduj zrzut`). *Odrzucone:* oglądanie tylko przez użytkownika.

## 2026-11-28 – wypytanie o wygląd (makiety)

- **Jedna kategoria na wpis; kategoria jako kolorowa pastylka z nazwą (tictac, styl tagów Notion).** Sumy kategorii zawsze dają całość miesiąca. *Odrzucone:* kategoria główna + tagi, kilka równorzędnych kategorii; sama kropka, kropka z szarą nazwą.
- **Lista w grupach po dniach z sumą dnia; wiersz: nazwa, pastylka, kwota.** *Odrzucone:* tabela z kolumnami jak w Notion, tabela tylko na komputerze.
- **Komputer: lista na środku, po prawej stały panel z bilansem, limitami i wykresem.** Ta zmiana zastępuje zakładki Wpisy / Limity / Ustawienia i „ekran główny bez limitów” z wypytania o projekt – powód: użytkownik chce widzieć wszystko naraz. *Odrzucone:* kafelki nad listą, osobne zakładki.
- **Telefon: karty przesuwane w bok z kropkami, kolejność Podsumowanie (bilans + limity) → Wpisy → Wykres; start na Podsumowaniu.** *Odrzucone:* stos kart w pionie, dolne zakładki; start na liście wpisów.
- **Ustawienia pod ikoną ⚙ w nagłówku; dotknięcie karty limitów otwiera ich edycję.** *Odrzucone:* Ustawienia jako czwarta karta.
- „+” widoczny na każdej karcie; szybki wpis bez zmian, na komputerze ten sam panel wyśrodkowany. (założenie)

## 2026-11-28 – makiety, druga wersja (po przeglądzie aplikacji YNAB, Copilot, Monzo, Emma, Revolut, Money Manager)

- **Wiersz wpisu: nazwa, pod nią mała pastylka kategorii z ikonką; kwota po prawej; gęściej niż w pierwszej makiecie.**
- **Każda kategoria ma ikonę; ta sama ikona na liście, przy limicie i na wykresie.** Konkretny zestaw ikon – osobna karta (biblioteka albo własne).
- **Limit: szary pasek, kreska „gdzie powinieneś być dziś”, tekst „zostało 180”; żółty, gdy wydajesz szybciej niż tempo miesiąca; po przekroczeniu czerwony tylko odcinek ponad limit i znak „!”.** Mniej koloru. *Odrzucone:* pasek w kolorze kategorii, żółty od 90% limitu, pasek z procentem.
- **Podsumowanie: wpływy / wydatki / zostało z ikonkami, „w limitach zostało X zł, ok. Y zł dziennie” i wykres wydatków narastająco na tle zeszłego miesiąca i tempa limitów.**
- **Wykresy: pierścień z sumą w środku i listą kategorii (%, kwota), paski kategorii, kalendarz miesiąca z sumą dnia; na komputerze przełączane w jednej karcie, na telefonie jeden pod drugim.** *Odrzucone:* sam wykres paskowy.
- **„Największe wydatki”: 5 pozycji z paskiem i procentem wydatków miesiąca.**
- **Komputer: filtr listy pastylkami kategorii; klawisz N = nowy wpis.**
- **Ikony: zestaw Phosphor (MIT, grubość regular) – do aplikacji kopiowane tylko używane pliki SVG z licencją, bez zależności w Ruście.** Wybór z porównania czterech zestawów na danych z makiet. *Odrzucone:* Lucide (polecany), Tabler, Heroicons (brak auta i kubka), paczka dioxus-free-icons (1,5 MB, od ponad roku bez wydania), ikony rysowane samemu.
- **Ikony i komponenty zawsze darmowe i open source, gdzie to możliwe; inaczej rysowane samemu – zawsze z porównaniem zestawów do wyboru.**

- 2026-11-28, krok 1 wdrożenia: gotowe słowa z makiet (biedra, biedronka, lidl, żabka, orlen, bilet, uber, kawa, starbucks, czynsz, ikea, prąd, kino, netflix, apteka, wypłata); słowo musi wystąpić w nazwie w całości („kawałek” to nie „kawa”), bez znaczenia wielkość liter i polskie znaki („zabka” = „żabka”). (założenie)
- Ikony Phosphor w wersji 2.1.1 z paczki `@phosphor-icons/core` (cdn.jsdelivr.net), pliki SVG i LICENSE w `src/ikony/`. Kolory kategorii jak w makietach. (założenie)

- 2026-11-28, krok 2: poprawka kategorii zapamiętywana dla całej nazwy (bez wielkości liter i polskich znaków) i wygrywa z gotowymi słowami; zmienia tylko ten wpis, wcześniejsze wpisy o tej nazwie zostają. W panelu nowego wpisu wybór rozwija się w panelu (tekst zostaje), z listy – osobny panel od dołu. Pamięć poprawek tylko do zamknięcia apki, dopóki nie ma zapisu do pliku. (założenie)

- 2026-11-28, krok 3: jak w makiecie – nagłówek dnia „Dziś / Wczoraj / cz 26.11” z sumą dnia (wydatki i wpływy razem), w obrębie dnia ostatnio dodany wpis na górze, kwota wydatku w wierszu bez minusa i „zł”, wpływ z „+” na zielono. (założenie)

- 2026-11-28, krok 4: jeden ekran z trzema kartami (Podsumowanie, Wpisy, Wykres): na telefonie przesuwane w bok, startuje od Podsumowania jak w makiecie; na komputerze (od 760 px szerokości) siatka – lista po lewej, podsumowanie i wykres w prawym panelu. Ustawienia ⚙ jeszcze nie ma. (założenie)

- 2026-11-28, dane wykresów (bez ekranu): liczone tylko wydatki wybranego miesiąca, kwoty dodatnie. Procent kategorii metodą największych reszt (w dół, brakujące punkty do największych reszt, przy remisie wyżej na liście), więc lista zawsze sumuje się do 100%. Kategorie o równej kwocie w kolejności pierwszego wpisu. Największe wydatki przy równej kwocie: wcześniejsza data, potem wcześniej dodany. Kalendarz: tydzień od poniedziałku. (założenie)

- 2026-11-28, wykres narastająco (bez ekranu): wydatki narastająco dzień po dniu, w bieżącym miesiącu do dziś; zeszły miesiąc w całości albo brak serii, gdy nie było wydatków; linia tempa = suma limitów rozłożona równo na dni. (założenie)

- 2026-11-28, limity (bez ekranu): domyślne kwoty z makiety (Jedzenie 1000, Transport 500, Dom 1500, Kawiarnie 100, Rozrywka 200, Zdrowie 150); kwota 0 usuwa limit. Tempo dziś = limit × minione dni (z dzisiaj) ÷ dni miesiąca, w dół. Żółty, gdy wydane > tempo; przekroczony, gdy wydane > limit. „W limitach zostało” = suma „zostało” kategorii z limitem (także ujemnych), wydatki bez limitu się nie liczą; „ok. X zł dziennie” = zostało ÷ dni do końca (z dzisiaj), w dół; brak, gdy przekroczone. Miniony miesiąc: tempo = limit, bez kwoty dziennej. Limity jeszcze bez podziału na miesiące. (założenie)

- 2026-11-28, krok 8: na komputerze nad listą „+ Nowy wpis N” i pastylki kategorii obecnych w miesiącu (kolejność zestawu); dotknięcie filtruje, ponowne zdejmuje filtr; suma dnia liczy widoczne wpisy. N działa poza polami tekstowymi; pływające „+” tylko na telefonie. (założenie)

- 2026-11-28, kroki 5–7 (ekrany kart, jak w makiecie): Podsumowanie – nagłówek to nazwa miesiąca, kwoty bez „zł”, „Limity przekroczone o X zł” po przekroczeniu, bez limitów nie ma pola ani linii tempa; wykres w skali makiety, zeszły miesiąc ucięty do dni bieżącego. Limity – kolejność według wykorzystania, na telefonie 4 i „+N więcej”, „!” przy żółtym i czerwonym (jak w makiecie); edycja w panelu z polem dla 6 kategorii wydatków, „Zapisz”/Enter, puste lub 0 = bez limitu, błędna kwota nie zapisuje; tytuł „Limity na miesiąc” (limity jeszcze bez podziału na miesiące). Wykresy – łuki pierścienia z kwot, natężenie dnia jak w makiecie, „Największe wydatki” tylko na telefonie (na komputerze jak w makiecie – brak), pusty miesiąc z jednym komunikatem; bez „Dotknij dnia…”, bo tej funkcji nie ma. (założenie)

## 2026-11-28 – wypytanie o wyciągi z banku (ING, Revolut)

- **Transakcje z wyciągu CSV pobranego ręcznie z banku.** Nie znaleziono automatycznej wysyłki wyciągów ani w ING, ani w Revolucie; użytkownik woli bez obcej firmy. *Odrzucone:* open banking przez Enable Banking (polecane; GoCardless/Nordigen nie przyjmuje już nowych kont), czytanie powiadomień na Androidzie.
- **„Wczytaj wyciąg z banku” pod polem w panelu „+”; okno wyboru pliku** (uzupełnione niżej o podfolder „Wyciągi”). *Odrzucone:* podfolder „Wyciągi” w folderze Syncthinga (polecane), pozycja w Ustawieniach, ikona w nagłówku.
- **Transakcje od razu w budżecie z uproszczoną nazwą; pełny opis z banku w notatce przy wpisie (nowe pole wpisu); aplikacja podpowiada duble z ręcznymi wpisami.** *Odrzucone:* lista „Do przejrzenia” (polecane).
- **Grosze zaokrąglane do złotego (39,99 → 40, 39,49 → 39); dokładna kwota w notatce.** *Odrzucone:* ucinanie, wprowadzenie groszy.
- **Nazwy upraszczane regułą (bez numerów, miast, dopisków) i zapamiętywane z poprawek dla danej nazwy z banku.** *Odrzucone:* tylko reguła.
- **Duble: po wczytaniu pasek „N możliwe duble – przejrzyj”, lista par „Ten sam / Różne”.** *Odrzucone:* znaczek przy wpisie (polecane), scalanie samo.
- **Przelewy między własnymi kontami (np. doładowanie Revoluta z ING) pomijane po obu stronach.** *Odrzucone:* dopisywanie jak inne.
- **Pasek „Wczytano N transakcji z ING · Cofnij” cofa cały wyciąg.** *Odrzucone:* usuwanie tylko pojedynczo.
- **Tylko transakcje w PLN; inne waluty pomijane z komunikatem, ile pominięto.** *Odrzucone:* przeliczanie kursem.
- Bank rozpoznawany z pliku sam; ta sama transakcja z dwóch nachodzących wyciągów nie dubluje się; kategoria zgadywana jak przy ręcznym wpisie. Możliwy dubel = wydatek ±2 dni, kwota różna najwyżej o 2 zł; „Ten sam” zostawia kwotę z banku oraz nazwę i kategorię z ręcznego wpisu. Funkcja po zapisie do pliku; do testów potrzebny przykładowy MT940 z ING i CSV z Revoluta (zmienione kwoty i nazwy). (założenie)

## 2026-11-28 – odłożone sprawy z planu ramowego

- **Niewydana kwota limitu przepada na koniec miesiąca; nowy miesiąc liczy się od zera.** *Odrzucone:* przechodzenie na kolejny miesiąc, wybór przy kategorii.
- **Kontrast żółtego tekstu limitu zostaje jak w makiecie.** Wybór użytkownika.
- **Bez serwera w domu: dwa urządzenia otwierają jeden plik synchronizowany przez Syncthing.** *Odrzucone:* serwer z dostępem przez Tailscale.

- **Wpisy cykliczne jako „zaplanowane”: wyszarzone na liście, liczą się tylko do prognozy („w limitach zostało”, „ok. X zł dziennie”); stają się prawdziwym wpisem, gdy wyciąg przyniesie pasującą transakcję, albo po potwierdzeniu jednym dotknięciem.** Nie dublują się z wyciągami. Szczegóły do wypytania przy budowie, po wyciągach z banku. *Odrzucone:* dopisywanie samo w swoim dniu, brak wpisów cyklicznych.
- ~~**ING: wczytujemy wyciąg MT940 (stały, opisany układ pól); Revolut: CSV.**~~ – zastąpione 2026-11-28 przez CSV „Lista transakcji” z ING (niżej, „wypytanie o wdrożenie wyciągów”). Wyciągi ING mają dowolne okresy, nie miesiące. *Odrzucone:* PDF (wyciąganie tekstu, nowa biblioteka, psuje się przy zmianie wyglądu), PDF i MT940 razem.
- **Luka między wyciągami tego samego banku → pasek „Brak wyciągu ING za 19–24.11”.** Zaplanowany wpis z dni luki nie jest uznawany za brakujący. *Odrzucone:* bez ostrzeżenia.

## 2026-11-28 – wypytanie o zapis do pliku

- **Pierwszy start: ekran „Wybierz folder budżetu” (folder Syncthinga); drugie urządzenie wskazuje ten sam folder.** Dane nigdy nie leżą w dwóch miejscach. *Odrzucone:* start od razu z danymi w aplikacji i przenoszenie później.
- **Każde urządzenie pisze tylko do swojego pliku w folderze budżetu; aplikacja czyta wszystkie i składa jeden budżet.** Syncthing nie łączy zmian w jednym pliku i przy jednoczesnej zmianie tworzy kopie „.sync-conflict”. *Odrzucone:* jeden wspólny plik.
- **Czytelny tekst, linijka na zmianę (wpis z notatką, usunięcie, limit na miesiąc, pamięć poprawek kategorii i nazw z banku, wczytane wyciągi); błędna linijka pomijana z komunikatem.** Można zajrzeć i poprawić w edytorze. *Odrzucone:* JSON, format tylko dla aplikacji.
- **Kopia zapasowa raz dziennie (przy pierwszym otwarciu dnia) do podfolderu „Kopie”, 30 ostatnich.** Syncthing przenosi też pomyłki. *Odrzucone:* tylko wersjonowanie w Syncthingu.
- **Wyciągi: przycisk w panelu „+” oraz podfolder „Wyciągi” wczytywany sam przy otwarciu i po pojawieniu się pliku.** Zmienia wpis o samym oknie wyboru pliku. *Odrzucone:* tylko jeden sposób. Pobieranie wyciągów ze skrzynki e-mail odłożone: banki nie wysyłają ich same.
- Zapis od razu po każdej zmianie; wpis ma znacznik i czas zmiany, przy tym samym wpisie z dwóch urządzeń wygrywa późniejsza zmiana; plik urządzenia nazwany od nazwy urządzenia, aplikacja porządkuje tylko własny plik. Zmiana limitu działa od tego miesiąca w górę, minione miesiące zostają, nowy miesiąc kopiuje poprzedni. „Dziś” w strefie czasowej urządzenia. Pierwsza linijka pliku to wersja formatu; test ze stałym przykładem. Folder niedostępny → komunikat, nowe wpisy wstrzymane do jego powrotu. Przed budową sprawdzić wybór folderu na Androidzie w Dioxusie. (założenie)

- **Lokalna data przez `localtime_r` z biblioteki libc (MIT/Apache, 0.2.191 z 2026-10-16, już w projekcie przez dioxus-desktop).** Kilkanaście linijek, strefa i czas letni z systemu na Linuksie i Androidzie. *Odrzucone:* jiff, chrono (nowe zależności, setki KB). Sprawdzone ręcznie testem ze strefą polską (zima i lato).

- ~~Android: zgoda „Dostęp do wszystkich plików” i lista folderów w aplikacji~~ – zastąpione 2026-11-28 (niżej). **Pierwotnie:** Dioxus na Androidzie nie ma okna wyboru plików. *Odrzucone:* systemowe okno wyboru folderu (SAF) – osobny kod w Kotlinie, kilka razy więcej pracy. Linux: okno wyboru folderu z Dioxusa (rfd już w projekcie).

- 2026-11-28, zapis – wdrożenie: ustawienia urządzenia (folder, nazwa urządzenia = nazwa komputera, na Androidzie „telefon”) w `~/.config/budzet/ustawienia.txt`, poza Syncthingiem. Budżet bez żadnego limitu dostaje przy otwarciu domyślne limity od bieżącego miesiąca, zapisane w pliku. Folder zniknął przed startem → znów ekran wyboru z nazwą brakującego folderu; zniknął w trakcie → żółty pasek nad nagłówkiem, zmiana nie wchodzi na ekran, dopóki zapis się nie uda. Ten sam pasek pokazuje pominięte linijki i pliki z nowszej wersji. Kopia dnia przy otwarciu; pusty folder (pierwszy start) – bez kopii. (założenie)

- ~~2026-11-28, Android – wdrożenie~~ (zastąpione, niżej): bez zgody ekran „Dostęp do plików” z przyciskiem do ustawień Androida; po powrocie aplikacja sprawdza zgodę sama. Lista folderów startuje od `/storage/emulated/0`, ukryte foldery pominięte. Na Linuksie ta sama lista jako „albo przeglądaj foldery tutaj” (okno systemowe wymaga xdg-desktop-portal). Uprawnienia w `Dioxus.toml`; ustawienia urządzenia w prywatnym folderze aplikacji. Android 10 bez obsługi zapisu (szablon dx nie pozwala ustawić `requestLegacyExternalStorage`). (założenie)

## 2026-11-28 – folder na Androidzie (SAF) i synchronizacja na żywo

Dawniej „Otwarte, na później”; wszystko niżej jest zrobione (przemianowane 2026-12-14 przy ocenie projektu).

- **2026-11-28, Android: folder budżetu wybierany w systemowym oknie wyboru folderu Androida (SAF), bez zgód na pliki.** Powód: użytkownik na telefonie nie znalazł swojego folderu na liście w aplikacji i wybrał folder główny, więc dane trafiły poza Syncthinga; chce narzędzia Androida i żadnych pytań o zgody. Aplikacja zapamiętuje stałe prawo do wybranego folderu, a odczyt, dopisywanie i kopie idą przez Androida (moduł Kotlina w `android/`, dołączany przez `manganis::ffi`). *Odrzucone:* dalsza lista w aplikacji ze zgodą „Dostęp do wszystkich plików”; udostępnianie pliku do aplikacji (to tylko jednorazowy odczyt, bez stałego zapisu).
- 2026-11-28, SAF – wdrożenie: ustawienie `folder` to ścieżka na Linuksie albo adres `content://…` na Androidzie (format pliku ustawień ten sam). Stara ścieżka z poprzedniej wersji na Androidzie → ekran wyboru bez komunikatu o błędzie. Wspólny „folder” w bibliotece (`folder.rs`) obsługuje zapis i kopie na obu systemach. W module Androida wyłączone wyciąganie adnotacji, bo wymagało pobrania lint-gradle (budowanie bez sieci). `manganis` jako bezpośrednia zależność tylko dla Androida, ta sama wersja co w dioxus. (założenie)
- **2026-11-28, synchronizacja na żywo: folder czytany od nowa przy każdym powrocie do aplikacji i co 5 s, gdy jest otwarta.** Wpis z drugiego urządzenia pojawia się sam kilka sekund po synchronizacji. *Odrzucone:* tylko przy powrocie (dwie otwarte aplikacje nie widzą swoich wpisów), przycisk „Odśwież”. Własny plik zostaje z pamięci (trafia tam dopiero po zapisie), ekran zmienia się tylko, gdy coś doszło; błąd odczytu przy odświeżaniu bez komunikatu. (założenie)

## 2026-11-28 – wypytanie o wdrożenie wyciągów

- **Telefon: „Udostępnij → Budżet” z aplikacji banku albo z Pobranych; plik trafia do podfolderu „Wyciągi” i wczytuje się sam.** Przycisk „Wczytaj wyciąg z banku” w panelu „+” otwiera systemowe okno wyboru pliku. *Odrzucone:* tylko okno wyboru pliku, tylko folder „Wyciągi”.
- **Wczytany plik przenoszony do „Wyciągi/Wczytane”.** Folder „Wyciągi” pokazuje tylko nowe pliki, oryginał zostaje. *Odrzucone:* zostawianie na miejscu, usuwanie.
- **Przelewy między własnymi kontami rozpoznawane po opisie (ING → „Revolut”, w Revolucie doładowanie z ING), bez ustawień.** *Odrzucone:* numery własnych kont w ustawieniach.
- **Notatka (pełny opis z banku) rozwija się po dotknięciu wpisu.** *Odrzucone:* zawsze pod nazwą, tylko w pliku.
- **Wpis z wyciągu wygląda na liście jak ręczny (bez znacznika banku).** *Odrzucone:* dopisek „· ING”/„· Revolut” (polecane).
- **Plik danych w wersji 2 (`budzet 2`), gdy zawiera linijki wyciągów; pliki w wersji 1 wczytują się dalej (test ze stałym przykładem).** Stara aplikacja zgłasza „zaktualizuj aplikację” zamiast liczyć bez części danych. *Odrzucone:* nowe linijki w wersji 1.
- **ING: CSV „Lista transakcji” (oba konta: Mobi i Oszczędnościowe); MT940 niepotrzebny.** Zmienia wcześniejszy wybór MT940: plik CSV użytkownik umie pobrać, ma numery transakcji. *Odrzucone:* MT940, oba, PDF.
- **Tylko transakcje zaksięgowane; w toku (blokady w ING, „Pending” w Revolucie) pomijane z komunikatem, wchodzą z następnego wyciągu.** *Odrzucone:* wczytywanie od razu i zamiana po zaksięgowaniu.
- Przelewy własne obejmują też ING Mobi ↔ Oszczędnościowe. Kwota z Revoluta = kwota minus opłata. (założenie)
- Ta sama transakcja wczytana na dwóch urządzeniach dostaje ten sam identyfikator (z banku, daty, kwoty i opisu), więc się nie dubluje; wyciąg w „Wyciągi” wczytuje urządzenie, które pierwsze go zobaczy. Prawdziwe pliki do przykładów w `prywatne/` (poza gitem). (założenie)
- 2026-11-28, plik danych w wersji 2 – wdrożenie: nowe linijki `wyciag <id> <ING|Revolut> <od> <do> "plik" <liczba wpisów> @czas` i `nazwa-z-banku "surowa" "nazwa" @czas` oraz znacznik `wyciag=<id>` przy wpisie (po notatce, przed czasem); w pliku z nagłówkiem `budzet 1` to błędne linijki. Nagłówek zmienia się na `budzet 2` przy dopisaniu pierwszej takiej linijki (plik zapisany od nowa przez plik tymczasowy i zmianę nazwy; na Androidzie nadpisanie trybem „wt”), stare linijki zostają. Linijka wpisu opisuje cały wpis, więc znacznik wyciągu, jak notatkę, aplikacja przenosi przy każdej zmianie wpisu; ten sam wyciąg (to samo id) liczy się raz, nazwa z banku – wygrywa późniejsza. (założenie)

## 2026-11-28 – wczytanie wyciągu do budżetu (logika)

- Pomijane transakcje liczy się jednym powodem w kolejności: w toku, przelew własny, inna waluta (np. wymiana PLN→EUR w Revolucie to przelew własny, a nie „inna waluta”; komunikat o innej walucie dotyczy tylko prawdziwych wydatków za granicą). Transakcje odrzucone i cofnięte w Revolucie (DECLINED, REVERTED) czytnik pomija sam, nie wchodzą do liczb. (założenie)
- ~~Kwota 0 zł po zaokrągleniu (np. 0,30 zł odsetek) też trafia do budżetu jako wpis 0 zł; dokładna kwota w notatce.~~ – zastąpione 2026-12-14: pomijana i liczona w „Pominięto” (niżej).
- Notatka: `surowa nazwa · tytuł · −39,99 zł` (puste części pominięte, znak „−” albo „+”). Surowa nazwa = kontrahent, a gdy pusty – tytuł; to ona jest kluczem `nazwa-z-banku` (początek notatki, `surowa_nazwa`). Nazwa wpisu bez kontrahenta: uproszczony tytuł, a gdy i tego brak – nazwa banku. (założenie)
- Uproszczenie nazwy: tekst do przecinka/średnika, bez cudzysłowów, przedrostków Revoluta („Transfer from”, „To”…) i pośrednika przed gwiazdką („PAYPAL *NETFLIX” → „Netflix”); koniec przy pierwszym słowie z cyfrą, adresie („UL.”), formie prawnej „SP./GmbH/Ltd”, separatorze „-” albo znanym mieście; adres strony daje samą nazwę („allegro.pl” → „Allegro”); pomijane „S.A.” i skróty z kropkami („P.H.U.”); na końcu odpadają „SKLEP”, „NR”, kody krajów; najwyżej 4 słowa; słowa pisane samymi wielkimi albo małymi literami dostają wielką pierwszą literę, mieszane („McDonald's”) zostają. Nieznane małe miejscowości i ulice zostają w nazwie (np. „Uber Meester Treublaan”) – poprawi je pamięć nazw z banku. (założenie)
- Id wpisu: `ing-<numer transakcji>`; bez numeru (Revolut) `<bank>-<16 znaków skrótu FNV-1a>` z banku, daty, kwoty w groszach, waluty, kontrahenta, tytułu, konta i numeru kolejnego identycznej transakcji w pliku (liczonego tylko wśród wczytywanych). (założenie)
- Id wyciągu: `<bank>-<od>-<do>-<8 znaków skrótu wszystkich transakcji pliku>` – ten sam plik na dwóch urządzeniach daje to samo id, inny plik z tego samego okresu (np. pobrany później, gdy blokady się zaksięgowały) – inne. Czytnik ING nie podaje numeru listy ani konta, więc skrót zastępuje numer dokumentu. (założenie)
- `liczba_wpisow` wyciągu = wpisy w budżecie z jego znacznikiem po wczytaniu (przy pierwszym wczytaniu = dodane; drugi raz ten sam plik nie zeruje liczby). Cofnięcie usuwa wszystkie wpisy ze znacznikiem (także poprawione) i dopisuje ten sam wyciąg z liczbą 0 – „0” znaczy „nie liczy się jako wczytany”. W obecnym formacie nie da się odróżnić wyciągu cofniętego od wyciągu, z którego nic nowego nie doszło (wszystko już było z nachodzącego pliku); do wykrywania luk to wystarczy, bo jego okres pokrywa tamten plik. (założenie)
- Ponowne wczytanie po „Cofnij” przywraca wpisy: `scal` rozstrzyga wpis i usunięcie tego samego id po czasie, a nowe wczytanie ma późniejszy. To samo dotyczy wpisu z wyciągu usuniętego pojedynczo – wróci z nachodzącego wyciągu (do rozważenia przy usuwaniu wpisów i dublach). (założenie)

## 2026-11-28 – wczytanie wyciągu do budżetu (ekran, Linux)

- „Wczytaj wyciąg z banku” to szeroki cichy przycisk pod wskazówką w panelu „+”; otwiera okno wyboru pliku (filtr `.csv`). Błąd pliku (nie ING/Revolut, zły wiersz, pusty) pokazuje się w panelu, nic nie zapisując. Na Androidzie przycisk na razie ukryty – okno wyboru pliku i „Udostępnij” to krok 5. (założenie)
- Po wczytaniu panel się zamyka, widok przechodzi na miesiąc końca wyciągu, a na dole stoi ciemny pasek „Wczytano N transakcji z ING” z drugą linijką „Pominięto: 5 w toku, 8 przelewów własnych · 3 już były”, przyciskiem „Cofnij” (tylko gdy coś doszło) i „×”. Pasek zostaje do zamknięcia albo cofnięcia. Gdy nic nie doszło: „Z wyciągu ING nic nowego”. (założenie)

## 2026-11-28 – dotknięcie wpisu: nazwa i opis z banku

- **Dotknięcie wiersza otwiera panel od dołu: pole nazwy (Enter zapisuje), kwota, kategoria, data i pełny opis z banku.** Dotknięcie pastylki dalej zmienia kategorię. *Odrzucone:* rozwinięcie w wierszu.
- **Poprawiona nazwa wpisu z wyciągu trafia do wszystkich wpisów z tą samą nazwą z banku i jest zapamiętana na kolejne wyciągi.** *Odrzucone:* tylko ten wpis i następne.
- Ręczny wpis (bez wyciągu): nowa nazwa tylko dla niego, bez zapamiętania; kategoria przy zmianie nazwy zostaje; pusta nazwa nic nie zmienia. Panele trzymają id wpisu, nie pozycję na liście (odświeżanie co 5 s może ją przesunąć). (założenie)

## 2026-11-28 – folder „Wyciągi” czytany sam

- Aplikacja zakłada „Wyciągi/Wczytane” przy otwarciu; pliki leżące wprost w „Wyciągi” czyta przy otwarciu i przy każdym odświeżeniu (co 5 s, po powrocie do aplikacji). Pomija podfoldery, pliki ukryte i tymczasowe (`.syncthing…`, `~…`, `.tmp`, `.part`, `.crdownload`). (założenie)
- Po udanym zapisie plik trafia do „Wyciągi/Wczytane”; zajęta nazwa dostaje „ (2)”, „ (3)”… Pasek „Wczytano N · Cofnij” jak przy ręcznym wczytaniu, pokazuje ostatni wyciąg, z którego coś doszło; widok nie przeskakuje na inny miesiąc. (założenie)
- Plik, który nie jest wyciągiem (albo nie dał się przenieść), zostaje na miejscu z komunikatem raz na uruchomienie aplikacji i do końca sesji nie jest czytany ponownie (inaczej dopisywałby wyciąg co 5 s). (założenie)
- Folder dostał „dokładny odczyt bajtów” i „przeniesienie do podfolderu”: na Androidzie zwykły odczyt idzie przez tekst UTF-8, co psułoby CSV z ING w cp1250. (założenie)

## 2026-11-28 – animacje paneli

- **Panele od dołu wysuwają się (0,22 s) i chowają (0,18 s), zasłona pojawia się i znika płynnie; okno limitów na komputerze pojawia się z lekkim powiększeniem; przy „ogranicz ruch” w systemie – bez animacji.** Plan zaakceptowany przez użytkownika.
- Zamknięcie panelu czeka na koniec animacji (klasa „zamyka”, potem właściwe zamknięcie); naraz chowa się najwyżej jeden panel, drugie zamknięcie w trakcie nic nie robi. Pasek „Wczytano N” bez animacji. (założenie)

## 2026-11-29 – wypytanie o wyciągi na telefonie (krok 5)

- **Po „Udostępnij → Budżet” Budżet się otwiera, przechodzi na miesiąc końca wyciągu, a na dole pokazuje pasek „Wczytano N · Cofnij”, tak jak po wczytaniu przyciskiem.** *Odrzucone:* dymek i powrót do aplikacji, z której udostępniono; otwarcie bez przeskoku miesiąca.
- **Udostępniony plik, który nie jest wyciągiem, nie trafia do „Wyciągi”; komunikat pokazuje się w ciemnym pasku na dole z „×”.** *Odrzucone:* wrzucenie do folderu mimo to; żółty pasek u góry.
- **Udostępnia się jeden plik naraz.** Przy kilku zaznaczonych plikach Budżetu nie ma na liście udostępniania. *Odrzucone:* kilka plików naraz (polecane).
- **Plik wybrany przyciskiem w panelu „+” na telefonie jest czytany na miejscu, bez kopii, jak na laptopie.** *Odrzucone:* kopia do „Wyciągi/Wczytane”.
- **Udostępnienie bez wybranego folderu budżetu → ekran wyboru folderu, a po wyborze plik wczytuje się sam.** *Odrzucone:* komunikat „udostępnij jeszcze raz”.
- Budżet jest na liście udostępniania dla CSV, tekstu i plików bez określonego typu, nie dla zdjęć. Zajęta nazwa w „Wyciągi” dostaje „ (2)”. Ten sam plik udostępniony drugi raz daje „nic nowego”. Laptopa, dubli i luk ten krok nie rusza. (założenie)
- 2026-11-29, krok 5 – wdrożenie: przycisk i „Udostępnij” to niewidoczne okna w module Kotlina (jak wybór folderu); plik przechodzi do Rusta jako nazwa i dokładne bajty (Base64), a ekran odbiera go po powrocie do aplikacji. Okno wyboru pliku bez filtra typów (Pobrane podają CSV różnie), plik nie-wyciąg odrzuca czytnik. Udostępniony plik: zapis do „Wyciągi” (nazwa bez ukośników, kropki na początku i końcówki pliku tymczasowego, pusta → „wyciąg.csv”), wczytanie od razu, przeniesienie do „Wczytane”; gdy zapis kopii się nie uda, wyciąg i tak się wczytuje z komunikatem. Zapis plików na Androidzie zawsze bajt w bajt (wcześniej przez tekst UTF-8). Pasek błędu chowa się, gdy przyjdzie nowsze wczytanie. (założenie)
- 2026-11-29, naprawa: nowy plik w folderze SAF zakładany z typem z rozszerzenia (np. `.csv` → `text/comma-separated-values`, nieznane → `application/octet-stream`), bo przy „text/plain” Android dokleja „.txt” do nazwy; gdy dostawca i tak zmieni nazwę, zapis zgłasza błąd zamiast pisać do innego pliku. (założenie)

## 2026-11-29 – „Wstecz” na Androidzie chowa panel

- „Wstecz” chowa otwarty panel tak samo jak dotknięcie zasłony (z animacją), a na ekranie bez panelu wychodzi z aplikacji jak dotąd. Sposób: aktywność z szablonu dx (wry) na „Wstecz” cofa historię WebView, gdy jest dokąd; przy pojawieniu się zasłony panelu skrypt dokłada wpis historii, „Wstecz” go zdejmuje i klika zasłonę, a panel zamknięty inaczej zdejmuje wpis sam. Panele rozpoznawane po klasie `zaslona`, więc bez zmian w Kotlinie i w ekranach. Tylko Android; na Linuksie bez zmian (Escape, zasłona). Drugie „Wstecz” w trakcie animacji chowania wychodzi z aplikacji. *Odrzucone:* własna obsługa klawisza w Kotlinie (nadpisanie aktywności z szablonu dx); osobny stan „otwarty panel” w Ruście dla każdego panelu. (założenie)

## 2026-11-29 – style gotowe przed pierwszą klatką

- Style aplikacji są wbudowane w `<head>` strony startowej (konfiguracja Dioxusa „custom head”, na Linuksie i Androidzie), a nie doklejane przez `document::Style`. Powód: w dioxus-desktop 0.7.10 `document::Style` wstawia `<style>` skryptem w efekcie po pierwszym renderze, więc na telefonie przez klatkę było widać stronę bez stylów (wielkie ikony SVG, zwykłe przyciski). Wygląd na Linuksie bez zmian (zrzuty piksel w piksel jak przed zmianą). *Odrzucone:* stały kolor tła WebView (`with_background_color`) – aplikacja ma motyw jasny i ciemny, a kolor byłby jeden; krytyczne reguły powielone na elementach – więcej miejsc do pilnowania. (założenie)
- 2026-11-29: na telefonie potwierdzone – „Wstecz” chowa panele, przy starcie nie ma już klatki bez stylów.

## 2026-11-29 – repozytorium na GitHuba

- **`.gradle/`, `.kotlin/` i `.android/` poza gitem; na GitHuba idzie osobna gałąź `github` z jednym commitem z obecnym kodem, pełna historia zostaje lokalnie na `main`.** Powód: w historii jest 1,1 GB pamięci Gradle z plikami po 155 i 177 MB, które GitHub odrzuca (limit 100 MB). *Odrzucone:* przepisanie całej historii (nieodwracalne, nowe narzędzie, blokada gita), samo wyjęcie bez pusha.
- `.android/` wyjęty też dlatego, że `analytics.settings` ma stały identyfikator statystyk Google. Pliki zostają na dysku, budowanie bez zmian. (założenie)
- **2026-11-29: licencja MIT** (wybrana przez użytkownika przy zakładaniu repozytorium na GitHubie; plik `LICENSE`).

## 2026-11-29 – pole limitu zaznacza całą kwotę

- **Dotknięcie pola limitu zaznacza całą kwotę, więc wpisana zastępuje starą; drugie dotknięcie tylko stawia kursor (poprawa jednej cyfry).** Powód: kwota jest dosunięta do prawej, a dotknięcie pustego miejsca z lewej stawiało kursor przed nią, więc cyfry dopisywały się z przodu (500 → 22 500). *Odrzucone:* kursor zawsze na końcu (nadal trzeba kasować), węższe pole (trudniej trafić, kasowanie zostaje).
- Zaznaczenie przy fokusie i jeszcze raz przy kliknięciu kończącym to samo dotknięcie, bo puszczenie palca w WebKit stawia kursor w miejscu dotknięcia. Sprawdzenie w scenariuszu zrzutów (`sprawdz_limit`): scenariusz kończy się błędem, gdy zapisana kwota się nie zgadza. (założenie)

## 2026-11-29 – jedna gałąź `main` zamiast gałęzi `github`

- **Jedna gałąź `main`, wysyłana na GitHub wprost; stara lokalna historia (z pamięcią Gradle ponad limit GitHuba) usunięta na dobre, nowa zaczyna się od historii z GitHuba.** Powód: dwie gałęzie to niepotrzebna komplikacja (wybór użytkownika: „upraszczajmy, wróćmy do jednego brancha”, „usuń starą historię i pilnuj nowej”). Zastępuje decyzję o gałęzi `github` z tego dnia. *Odrzucone:* stara historia zachowana lokalnie w zakładce; przepisanie całej historii (`git filter-repo`).
- Pilnowanie nowej historii: bramka odrzuca pliki powyżej 5 MB (największy dziś plik ma 137 KB), a zasada każe sprawdzać każdy dodawany plik pod kątem prywatnych danych, bo każdy commit trafia na GitHub. (założenie: limit 5 MB)

## 2026-11-30 – wypytanie o duble, usuwanie i zaznaczanie wpisów, logo, ciemny motyw

- **Najpierw ciemny wygląd: nowe ekrany projektowane i oglądane najpierw w ciemnym motywie (telefon użytkownika jest w ciemnym); zrzuty `./zbuduj zrzut` mają też obejmować ciemny.**
- **Logo bez animacji: ikona – odręczne przekreślone „Z”, złoty krem #E9D8A6 na zieleni #2F6F4F; systemowy ekran startowy z samym „Z” na zieleni i zielonym paskiem stanu.** Animacja „BudƵet” odpada, więc nie trzeba wybierać czcionki. *Odrzucone:* animacja startu (ustalona 2026-11-29). Tylko telefon, laptop bez zmian. (założenie: zakres jak w `_prototyp/ikona/USTALENIA.md`)
- **„Różne” przy parze dubli zapamiętywane w pliku budżetu** (para nie wraca, także na drugim urządzeniu; nowa linijka, stare pliki dalej się wczytują). *Odrzucone:* tylko do zamknięcia aplikacji.
- **Pasek „N możliwe duble – przejrzyj” widoczny, dopóki są nierozstrzygnięte pary** (także z wyciągu wczytanego na innym urządzeniu i gdy ręczny wpis dopisano po wyciągu). *Odrzucone:* tylko zaraz po wczytaniu.
- **Przegląd dubli: panel od dołu, po jednej parze z licznikiem „1 z 3”; „Cofnij” ostatniej decyzji („Ten sam” albo „Różne”).** *Odrzucone:* lista wszystkich par, brak cofania.
- **Cofnięcie całego wyciągu usuwa też wpis połączony „Ten sam” (ręczny nie wraca).** *Odrzucone:* przywrócenie ręcznego wpisu (polecane).
- **Usuwanie pojedyncze: „Usuń” w panelu wpisu; do tego tryb zaznaczania jak w aplikacji pocztowej – przytrzymanie wpisu (telefon) albo kratki przy wpisach (komputer) zaznacza, górny pasek zamiast „‹ miesiąc ›” pokazuje „✕ N zaznaczone · Usuń · Kategoria · Ten sam”.** „Ten sam” łączy ręcznie dwa zaznaczone wpisy (ręczny + z wyciągu), gdy aplikacja pary nie wyłapała. *Odrzucone:* potwierdzenie „Na pewno?”, Ctrl+klik i samo przytrzymanie na komputerze, „Zaznacz wszystkie”, „Zmień datę”.
- **Usuwanie od razu, z paskiem „Usunięto … · Cofnij”.** *Odrzucone:* potwierdzenie „Na pewno?”.
- **Usunięty pojedynczo wpis z wyciągu nie wraca z nachodzącego wyciągu (wróci tylko przez „Cofnij”).** *Odrzucone:* wraca z każdym wyciągiem z tymi dniami.
- „Ten sam” z zaznaczenia tylko dla pary ręczny + z wyciągu, z tym samym wynikiem co w przeglądzie dubli. Zbiorcza zmiana kategorii działa jak pojedyncza (zapamiętuje poprawkę dla nazwy). (założenie)

## 2026-11-30 – uwagi do ekranów (przesuwanie, dopiski, komentarz, wygląd kart)

- **Przesuwanie między ekranami Podsumowanie / Wpisy / Wykres: krótki ruch ok. 0,15 s** (dotąd wolne przewijanie przeglądarki). Animacje panelu „+” i edycji zostają. *Odrzucone:* natychmiast, bez ruchu.
- **Objaśnienia wykresów znikają** („Kreska = gdzie powinieneś być dziś…”, „Im ciemniej, tym więcej wydane.”). **Podpowiedź w panelu „+” to sam ogólny przykład „kwota, nazwa, komentarz”**, bez objaśnień o wpływie i dacie.
- **Trzecia część wpisu po przecinku to komentarz (notatka wpisu): „39, biedronka, zakupy na weekend”.** Sama data na końcu („, 12.11”) dalej działa. *Odrzucone:* tylko zmiana podpowiedzi.
- **Wygląd ekranów i ich nazwy („karty brzydkie, nazwy nie pasują do treści”) – prototyp kilku wariantów w ciemnym motywie do przeklikania.**
- 2026-11-30, logo – wdrożenie: dx nie ma ustawienia ikony na Androida (szablon zapisuje swoją przy każdym budowaniu), więc `Dioxus.toml` podaje własny manifest (`android/manifest-aplikacji/`, kopia szablonu dx 0.7.11) z ikoną `budzet_ikona` i motywem `BudzetMotyw` z modułu `android/`. Motyw: jasny/ciemny jak w systemie (DayNight zamiast stałego jasnego), tło okna = tło aplikacji (bez białego mignięcia), na Androidzie 12+ ekran startowy z „Z” na zieleni. Pasek stanu bez zmian. Przy aktualizacji dx trzeba porównać manifest z nowym szablonem. (założenie)
- 2026-11-30, przesuwanie – wdrożenie: przewijanie przeglądarki z dociąganiem (`scroll-snap`) nie ma ustawienia tempa, więc karty przesuwa własny skrypt: palec prowadzi, po puszczeniu dociąganie 0,15 s do następnej karty, gdy przesunięta o 1/5 szerokości albo szybkim ruchem (>0,4 px/ms), inaczej powrót; pionowe przewijanie zostaje przeglądarce. Myszą się nie przesuwa (na komputerze karty stoją obok siebie). (założenie)
- 2026-11-30, komentarz – wdrożenie: po nazwie wszystko jest komentarzem (także z przecinkami), a ostatnia część w postaci „dzień.miesiąc” to data („39, sklep, zakupy, 12.11”); komentarz trafia do notatki wpisu (format pliku bez zmian) i widać go w podglądzie panelu. Panel „+” bez szarej podpowiedzi – tylko przykład w polu „np. 39, sklep, zakupy na weekend”. W przykładach w aplikacji „sklep” zamiast „biedra” (prośba użytkownika). Komunikat „Za dużo przecinków” zniknął. (założenie)

## 2026-11-30 – zmyślone wyciągi do testów poza GitHubem

- **Folder `przyklady/wyciagi/` tylko na dysku (poza gitem, w `.gitignore`); testy na plikach wczytują go w czasie testu, a bez niego kończą się od razu z komunikatem „pominięty”.** Użytkownik usunął folder z GitHuba. *Odrzucone:* krótkie dane wpisane w kod testów, usunięcie testów na plikach. Starsze wersje plików zostają w historii gita (także w GitHubie dla już wysłanych commitów). Scenariusz zrzutów bez folderu pokazuje sam błędny plik. (założenie: pominięty test wygląda w wyniku jak „ok”)

## 2026-11-30 – ekrany na telefonie: Limity · Wpisy · Podsumowanie (z prototypu)

- **Trzy ekrany w kolejności Limity · Wpisy · Podsumowanie** (propozycja użytkownika zamiast nazw z prototypu). *Odrzucone:* Podsumowanie · Wpisy · Wykres (dotychczasowe – nazwy nie pasowały do treści), Miesiąc · Wpisy · Na co (polecane), Budżet · Historia · Wydatki, tytuły-pytania bez paska.
- **Limity = ile zostało: „W limitach zostało X zł, ok. Y zł dziennie” i paski kategorii. Podsumowanie: wpływy, wydatki, bilans, wykres narastająco, kategorie, kalendarz dzień po dniu, największe wydatki.** *Odrzucone:* Limity jako sama lista pasków.
- **Wygląd jak w wariancie 1 prototypu: pasek nazw z pastylkami (zaznaczona ma tło), karty bez ramek z większym zaokrągleniem.** *Odrzucone:* ikony nad nazwami z podkreśleniem i sekcje oddzielone liniami, brak paska.
- 2026-11-30, ekrany – wdrożenie: start na Limitach; na karcie podsumowania „Zostało” przemianowane na „Bilans” (żeby nie myliło się z „W limitach zostało”); bez limitów blok „zostało” znika. Komputer: lista po lewej, po prawej Limity nad Podsumowaniem. (założenie)
- 2026-11-30, poprawki po próbie na telefonie: aktywny ekran zgłasza skrypt przesuwania tylko przy zmianie (nasłuch „onscroll” przekazywał do Rusta każde przewinięcie, także pionowe – zacinało); na telefonie wszystkie limity bez „+N więcej”; panel nowego wpisu wysuwa się 0,32 s i chowa 0,24 s (edycja bez zmian); główny pojemnik `overflow: clip`, żeby fokus pola w wysuwanym panelu nie przewijał strony. (założenie)

## 2026-12-01 – uwagi do kategorii, okna wpisu, Podsumowania i wyglądu

- **Zmiana kategorii wpisu z wyciągu działa jak zmiana nazwy: trafia do wszystkich wpisów z tą samą nazwą z banku (także wcześniejszych) i jest zapamiętana na kolejne wyciągi.** Nowy powód do otwarcia ustalenia z 2026-11-28 („zmienia tylko ten wpis”): prośba użytkownika. *Odrzucone:* tylko ten wpis.
- **Własne kategorie: dodawanie, zmiana nazwy, wybór ikony i koloru, usuwanie.** Zapis w pliku – osobna karta decyzji przed budową; stare pliki dalej się wczytują.
- **W oknie wpisu da się zmienić także kwotę i notatkę.** Projekt okna (wspólnego dla dodawania i edycji) – prototyp kilku wariantów.
- **Dotknięcie wiersza w dowolnym miejscu (także pastylki) otwiera to samo okno wpisu; kategoria zmienia się dopiero w nim. Zamiast niebieskiego prostokąta przy dotknięciu – lekkie przyciemnienie wiersza.** *Odrzucone:* osobny wybór kategorii z pastylki w wierszu.
- **Podsumowanie: jedna karta wykresu z przełącznikiem (pierścień, paski, może coś jeszcze) także na telefonie; karta „Kategorie – porównanie” znika. Kalendarz i „Największe wydatki” zostają osobnymi kartami.** *Odrzucone:* wszystkie wykresy pod sobą na telefonie.
- **Dotknięcie dnia w kalendarzu wysuwa od dołu wydatki z tego dnia.**
- **Większe litery w całej aplikacji (ok. 10%).**
- Notatka: edytowalny jest komentarz; opis z banku (jego początek to nazwa z banku, która łączy wpisy przy zmianie nazwy i kategorii) zostaje bez zmian. (założenie – do potwierdzenia przy oknie wpisu)
- Kalendarz osobną kartą także na komputerze (przełącznik: pierścień i paski), żeby telefon i komputer były zgodne. (założenie)
- **Okno wpisu (dodawanie i edycja): wariant 1 prototypu – jedna linijka „kwota, nazwa, komentarz” jak w panelu „+”; przy edycji pole wypełnione całą linijką wpisu, pod nim kwota, pastylka kategorii (dotknięcie rozwija wybór) i data; Enter zapisuje.** „Usuń” dojdzie z punktem 5 planu (usuwanie z „Cofnij”). *Odrzucone:* formularz z osobnymi polami i siatką kategorii, karta z wierszami rozwijanymi po dotknięciu (polecana).
- **Karta „Wydatki według kategorii”: trzy zakładki – Pierścień (domyślny), Paski, Słupki.** Słupki pionowe, kwota nad słupkiem, ikona i nazwa kategorii pod nim, najwyższy = największa kategoria. Zamyka pytanie o trzecią opcję przełącznika.
- **Karta „wpływy · wydatki · bilans” z wykresem narastająco wraca na górę ekranu Limity** (prośba użytkownika; zmienia ustalenie z 2026-11-30, że jest w Podsumowaniu). Podsumowanie zaczyna się od wykresu kategorii. Na komputerze karta stoi na górze prawej kolumny, nad „W limitach zostało”.
- **Litery w całej aplikacji o ok. 10% większe** (każdy rozmiar ×1,1, zaokrąglony do piksela).
- **Wbudowana czcionka Inter 5.3.0** (licencja OFL, `src/czcionki/`, ok. 130 KB w aplikacji, bez sieci). Wybrana, bo jako jedyna z porównanych ma znak „ƶ”. *Odrzucone:* Manrope (polecana, ale bez „ƶ”), Nunito (bez „ƶ”), czcionka systemowa. Zmiana czcionki w ustawieniach – w planie.
- **Pływający „+” na telefonie tylko na ekranie Wpisy**; na Limitach i Podsumowaniu go nie ma. Znika i pojawia się od razu przy zmianie ekranu. (założenie co do braku zanikania)
- **Nazwa w nagłówku i na ekranie wyboru folderu: „budżet” małą literą z „z” kreślonym (buƶet).** Kreska rysowana stylem na zwykłym „z”, bo w znaku „ƶ” z czcionki zlewa się z ukośną kreską litery. Czytnik ekranu czyta „budżet”. Tytuł okna, nazwa aplikacji w Androidzie i nazwy folderów bez zmian. (założenie)
- Ikona ekranu startowego jest już wektorowa (rysunek `budzet_znak` w XML od wdrożenia logo, 2026-11-30); bez zmian w kodzie – do sprawdzenia na telefonie, co wyglądało na bitmapę. (założenie)

## 2026-12-05 – magazyn Podmana bez sterownika btrfs

- **`zbuduj` nie wymusza sterownika magazynu obrazów; wybiera go Podman.** Powód: dysk to teraz ext4 i Podman odmawiał („is not on a btrfs filesystem”). Obraz narzędzi trzeba zbudować od nowa. *Odrzucone:* stały sterownik overlay (polecany).

## 2026-12-05 – bez kropek wskaźnika kart na telefonie

- **Kropki na dole ekranu (która karta jest otwarta) usunięte; ekran pokazują same zakładki u góry.** Powód: kropki wisiały nad przewijaną treścią bez tła i zasłaniały ją (na Limitach wyglądały jak kawałek paska kategorii). *Odrzucone:* własny pasek pod kartami (polecany), zanikające tło pod kropkami.

## 2026-12-05 – duble: wykrywanie par i „Różne” w pliku (krok 3 planu)

- **Nazwa rozstrzyga tylko przy kilku kandydatach** (ręczne „biedra” 40 zł łączy się z „Biedronka” 41 zł, a nie z „Orlen” 40 zł). Przy jednym kandydacie para powstaje mimo innej nazwy. Fałszywą parę odrzuca się przyciskiem „Różne”. *Odrzucone:* niepasująca nazwa wyklucza parę (ogólne nazwy, np. „zakupy”, traciłyby parę), sama data i kwota.
- Nazwy są podobne, gdy któreś słowa mają te same pierwsze litery, co najmniej 3 (bez wielkości liter i polskich znaków). Porównywana jest też surowa nazwa z banku. Gdy nazwa nie rozstrzyga, wygrywa bliższa data, potem bliższa kwota. Para to tylko dwa wydatki (wpływy nie). Każdy wpis jest w najwyżej jednej parze. Po „Różne” ręczny wpis może trafić do innego kandydata. (założenie)
- Plik budżetu w wersji 3: linijka `rozne <ręczny> <z wyciągu>`, a dla „Cofnij” ta sama linijka ze słowem `cofniete`. Nagłówek `budzet 3` dostaje dopiero plik, w którym jest taka linijka. Pliki w wersjach 1 i 2 wczytują się dalej (stałe przykłady w testach). Aplikacja sprzed tej zmiany nie przeczyta pliku z nagłówkiem 3, więc oba urządzenia trzeba zaktualizować, zanim ktoś oznaczy „Różne”. (założenie)

## 2026-12-05 – przegląd dubli na ekranie (krok 4 planu)

- **Pasek „N możliwe duble · Przejrzyj ›” na górze listy Wpisy** (jasny, przewija się z listą, widoczny tylko na ekranie Wpisy). *Odrzucone:* ciemny pasek na dole ekranu (przez kilka dni zasłaniałby dół listy i paneli).
- Panel przeglądu: „Możliwy dubel 1 z 2”, dwie ramki („Wpisane ręcznie”, „Z banku”: nazwa, kategoria, dzień, kwota, komentarz i opis z banku), przyciski „Różne” i „Ten sam”. Po ostatniej parze widać „Wszystko przejrzane” z „Cofnij” i „Zamknij”. „Cofnij” cofa po kolei wszystkie decyzje tego przeglądu, nie tylko ostatnią, i wraca do cofniętej pary. (założenie)
- „Ten sam”: zostaje wpis z wyciągu z kwotą i datą z banku, a nazwą, kategorią i komentarzem z ręcznego wpisu. Gdy ręczny wpis nie ma komentarza, zostaje komentarz wpisu z banku. Ręczny wpis znika. Nazwa z ręcznego wpisu trafia tylko do tego wpisu i nie jest zapamiętywana dla przyszłych wyciągów (ręczne nazwy bywają ogólne). Cofnięcie przywraca oba wpisy dokładnie takie, jak były. (założenie)
- Ciemny pasek „Wczytano…” chowa się na czas przeglądu dubli, bo zasłaniał przyciski „Różne” i „Ten sam” (widać to było na zrzutach). Po zamknięciu panelu wraca. (założenie)

## 2026-12-05 – po „Różne” nowa para tylko z podobną nazwą

- **Wpis z pary odrzuconej przyciskiem „Różne” dostaje nową parę tylko z kandydatem o podobnej nazwie.** Powód: na prawdziwych danych na telefonie ręczny wpis ze sklepu po odrzuceniu pary z podobną kwotą z innego sklepu od razu wracał z kolejnym wpisem z tego sklepu, a licznik rósł z „1 z 2” do „2 z 3”. *Odrzucone:* po „Różne” wpis wypada z przeglądu całkiem (prawdziwy dubel o innej nazwie zostałby po cichu), zostawić jak było.
- Działa w obie strony: odrzucony wpis z banku też wraca tylko z ręcznym wpisem o podobnej nazwie. Decyzja z rana („nazwa rozstrzyga tylko przy kilku kandydatach”) zostaje dla wpisów, które jeszcze nie były w odrzuconej parze. (założenie)

## 2026-12-05 – uwagi do panelu „+”, wykresów i listy

- **Panel „+”: przycisk „Zapisz” pod podglądem, nad „Wczytaj wyciąg z banku”, jak w panelu otwartego wpisu.** Enter dalej zapisuje.
- **Dotknięcie wydatku w „Największych wydatkach” albo w panelu dnia otwiera szczegóły bez edycji:** ramka jak w przeglądzie dubli (nazwa, kategoria, dzień, kwota, komentarz, opis z banku) i „Zamknij”. Szczegóły z panelu dnia zastępują go, a po zamknięciu panel dnia wraca. Podświetlenie wiersza w panelu dnia ma zaokrąglone rogi jak w „Największych wydatkach” (wcześniej przewijana lista ucinała je na brzegach). *Odrzucone:* dwa panele jeden na drugim.
- **Na liście wpisów własny komentarz szary, mniejszy, obok kategorii, ucięty wielokropkiem.** Pokazywany tylko komentarz wpisany przez użytkownika (także dopisany do wpisu z banku), nigdy opis z banku.
- Ciemny pasek „Wczytano…” i komunikat o pliku, który nie jest wyciągiem, chowają się przy każdym otwartym panelu i wracają po jego zamknięciu, bo zasłaniały przyciski paneli (widać to było na zrzutach przy szczegółach). Zamyka to sprawę paska zasłaniającego dół panelu dnia i panelu „+”. (założenie)

## 2026-12-05 – wypytanie o średnią dzienną i propozycje limitów

- **Średnia dzienna wydatków w nagłówku karty „Wydatki dzień po dniu” (zakładka Podsumowanie): „średnio 302 zł/dzień”.** *Odrzucone:* w środku pierścienia (znika przy paskach i słupkach), osobna karta na górze (więcej przewijania).
- **Średnia z oglądanego miesiąca: wydatki podzielone przez dni do dziś; miniony miesiąc – przez wszystkie jego dni; przyszły – bez średniej.** *Odrzucone:* ostatnie 3 pełne miesiące, obie liczby naraz.
- **Propozycja limitu kategorii: średnia wydatków z 3 ostatnich pełnych miesięcy przed oglądanym, zaokrąglona w górę do 50 zł.** *Odrzucone:* ostatni pełny miesiąc, średnia minus 10%.
- **Propozycje w panelu „Edytuj” limitów: szary dopisek „propozycja 950” przy kategorii; dotknięcie wpisuje kwotę do pola, zapis jak zwykle.** *Odrzucone:* karta z „Ustaw wszystkie”, propozycja tylko przy przekroczonych.
- Średnia tylko z wydatków (bez wpływów), w pełnych złotych. Przy krótszej historii propozycja z tylu pełnych miesięcy, ile jest; bez pełnego miesiąca albo bez wydatków w kategorii – bez propozycji. Nic nie zmienia się samo; format pliku bez zmian. (założenie, potwierdzone streszczeniem)
- Zbudowane 2026-12-05. Historia propozycji zaczyna się od miesiąca pierwszego wpisu w budżecie (nie kategorii), więc miesiąc bez wydatków w kategorii obniża jej średnią. Propozycja pokazuje się tylko przy kategoriach z polem limitu (bez „Wypłaty” i „Bez kategorii”). (założenie)

## 2026-12-05 – „Usuń” w panelu wpisu (punkt 5 planu)

- „Usuń” obok „Zapisz” w panelu wpisu: mniejszy, bez wypełnienia, czerwony napis. Usuwa od razu, panel się zamyka, na dole ciemny pasek „Usunięto „nazwa” · Cofnij · ×” (ten sam co po wczytaniu wyciągu; pasek jest jeden, nowszy zastępuje starszy). „Cofnij” przywraca wpis taki, jaki był, na to samo miejsce. (założenie – użytkownik kazał kontynuować bez pytania)
- Usunięty pojedynczo wpis z banku nie wraca z nachodzącego wyciągu (liczy się jako „już był”), także gdy usunięto go na innym urządzeniu. Wpisy usunięte przez „Cofnij” całego wyciągu wracają z ponownym wczytaniem jak dotąd. Rozróżnienie bez zmiany formatu pliku: cofnięcie wyciągu zapisuje usunięcia i wyciąg z liczbą 0 z jednym czasem, a pojedyncze usunięcie ma własny czas. Zastępuje założenie z 2026-11-29 o powrocie pojedynczo usuniętego wpisu. (założenie)
- Bez „Usuń” w panelu szczegółów (z wykresów i dnia) – tylko w panelu wpisu, jak w decyzji z 2026-11-30. (założenie)

## 2026-12-05 – zaznaczanie wpisów (punkt 6 planu), krok 1: zaznaczanie i zbiorcze „Usuń”

- Plan przyjęty przez użytkownika („ok”): przytrzymanie wpisu (telefon) / kratka przy wpisie (komputer) zaznacza; w trybie zaznaczania dotknięcie wpisu zaznacza albo odznacza zamiast otwierać; górny pasek „✕ N zaznaczone · Usuń” zamiast „‹ miesiąc ›”; koniec przez „✕”, „Wstecz” albo Esc; zbiorcze „Usuń” z paskiem „Usunięto 3 wpisy · Cofnij”. „Kategoria” i „Ten sam” w kolejnych krokach.
- Przytrzymanie: 0,45 s bez ruchu (ponad 10 px anuluje, więc przewijanie i przesuwanie kart nie zaznaczają); menu kontekstowe Androida (po ok. 0,5 s) też zaznacza, gdy licznik nie zdążył; klik po puszczeniu palca pomijany. Myszą się nie przytrzymuje, prawy przycisk niczego nie zaznacza. (założenie)
- Kratka na komputerze widoczna zawsze, na telefonie tylko w trybie zaznaczania; zaznaczony wiersz ma tło jak pastylka i zieloną kratkę z ✓. „Usuń” w pasku czerwony. „1 zaznaczony / 3 zaznaczone / 5 zaznaczonych”. (założenie)
- Zmiana filtra kategorii kończy zaznaczanie; wpisy, które zniknęły (np. usunięte na innym urządzeniu), wypadają z zaznaczenia same. Po zbiorczym usunięciu wpis z banku nie wraca z wyciągu, jak przy pojedynczym. (założenie)
- Krok 2 (2026-12-06): „Kategoria” w górnym pasku zaznaczania otwiera panel od dołu „Kategoria dla N wpisów” z tym samym wyborem co pastylka w panelu wpisu; wybór zapisuje od razu (każdy wpis jak przy pojedynczej zmianie, z poprawką dla nazwy i wpisami z banku o tej samej nazwie), zamyka panel i kończy zaznaczanie. Bez „Cofnij” (plan go nie przewidywał). Przyciski w pasku: „Usuń” czerwony, „Kategoria” zielony. (założenie)
- Scenariusz zrzutów: zmiany z „telefonu” mają znacznik sprzed godziny zamiast stałej 12:00 UTC – przed południem tamte były „z przyszłości” i przykrywały zmiany robione w aplikacji. (założenie)
- Krok 3 (2026-12-06): „Ten sam” w górnym pasku działa tylko dla dokładnie dwóch zaznaczonych – jednego ręcznego i jednego z banku (w dowolnej kolejności); inaczej przycisk szary. Wynik jak w przeglądzie dubli, pasek „Połączono „nazwa” z wpisem z banku · Cofnij” (ten sam pasek co po usunięciu; „Cofnij” przywraca oba wpisy). (założenie)
- Na telefonie w górnym pasku zaznaczania sama liczba („✕ 2 · Usuń · Kategoria · Ten sam”), bo „2 zaznaczone” obok trzech przycisków się nie mieści (wychodziło poza ekran); na komputerze pełne „2 zaznaczone”, czytnik ekranu dostaje pełny tekst. (założenie)
- Sprawdzenie na telefonie (2026-12-06): „Wstecz” przy panelu otwartym nad zaznaczaniem zamykał panel, a drugie „Wstecz” zamykało całą aplikację – wpis historii dodany po pierwszym „Wstecz” (bez dotknięcia ekranu) WebView pomija. Teraz jeden wpis historii na każdą otwartą warstwę, dokładany przy otwieraniu. Tło przycisków po najechaniu tylko przy myszy (`hover: hover`) – na ekranie dotykowym zostawało po dotknięciu (także „Wczytaj wyciąg” i lista folderów). (założenie)

## 2026-12-06 – wypytanie o własne kategorie

- **Wejście: na końcu każdego wyboru kategorii (okno wpisu, panel „+”, zaznaczanie) „+ Nowa kategoria” i „✎ Edytuj kategorie”.** *Odrzucone:* przycisk „Kategorie” na ekranie Limity, oba miejsca.
- **„Edytuj kategorie”: lista z uchwytem ≡ do przeciągania (palec i mysz); ta kolejność obowiązuje wszędzie (wybór, filtr, limity). Nowa kategoria staje przed „Bez kategorii”.** *Odrzucone:* stała kolejność z nowymi na końcu (polecana), alfabetycznie.
- **Jedna kategoria: panel od dołu jak okno wpisu – podgląd pastylki, pole nazwy, rząd ok. 12 kolorów, siatka ok. 40 ikon, „Usuń” i „Zapisz” (Enter też zapisuje).** *Odrzucone:* wiersz rozwijany w liście, prototyp przed decyzją.
- **Kolory: obecne 8 plus ok. 4 nowe, sprawdzone w jasnym i ciemnym motywie.** *Odrzucone:* tylko obecne 8, dowolny kolor z próbnika.
- **Ikony: ok. 40 wybranych z Phosphor (ten sam zestaw co dziś), dołożone do aplikacji.** *Odrzucone:* cały zestaw z wyszukiwarką, obecne 8 + emoji.
- **Każda nowa kategoria to kategoria wydatków (limity, wykresy); jedyną kategorią wpływów zostaje „Wypłata”.** *Odrzucone:* wybór „Wydatki / Wpływy” przy tworzeniu (polecany).
- **Usuwanie kategorii z wpisami: „N wpisów – przenieś do:” z wyborem kategorii (domyślnie „Bez kategorii”); limit znika; z „Cofnij”. Tak też scala się dwie kategorie.** *Odrzucone:* zawsze do „Bez kategorii”, usuwanie tylko pustych.
- **Zmiana nazwy na istniejącą: „Taka kategoria już jest”, „Zapisz” nieaktywne.** *Odrzucone:* scalenie przy zmianie nazwy.
- **Zapis: nowe linijki z czasem w tym samym pliku budżetu (nowa kategoria, zmiana nazwy / ikony / koloru, usunięcie, kolejność), scalane jak reszta – nowsza wygrywa. Plik bez tych linijek = gotowy zestaw.** *Odrzucone:* osobny plik z całą listą (konflikty Syncthinga, przepisywanie wpisów przy zmianie nazwy).
- Zmiana nazwy trafia do wszystkich wpisów (także dawnych), limitu i pamięci poprawek; pusta nazwa – „Zapisz” nieaktywne; nazwa do 20 znaków. Pusta kategoria usuwa się od razu, z „Cofnij”. „Bez kategorii” bez edycji i usuwania; gotowe kategorie (także „Wypłata”) da się zmieniać i usuwać. Nowe ikony pobierane raz z sieci (cdn.jsdelivr.net, jak wcześniejsze), za wiedzą użytkownika. (założenie)
- Budowa (2026-12-06): kategoria ma stałe id – gotowa swoją pierwotną nazwę, własna nazwę z chwili założenia (zajęte id dostaje numer: „Kawiarnie 2”); wpisy, limity i poprawki trzymają id, więc zmiana nazwy nie przepisuje wpisów. Linijki pliku (wersja 4): `kategoria-opis "id" "nazwa" ikona kolor`, `kategoria-usunieta "id" "cel"`, `kolejnosc-kategorii "id" …`; usunięcie działa też na wpisy dopisane później na innym urządzeniu, „Cofnij” to ponowny opis. Panel kategorii leży nad bieżącym panelem (własna zasłona, „Wstecz” zamyka tylko go); po usunięciu kategorii zamyka się lista, a pasek „Usunięto kategorię … · Cofnij” pojawia się po zamknięciu panelu pod spodem. Nowa kategoria dostaje pierwszy nieużywany kolor i ikonę. Po zamknięciu panelu nowej kategorii pole wpisu nie ma kursora – zapis przez „Zapisz”, nie Enter. (założenie)

## 2026-12-06 – limity listopada

- Zostają, jak są: złe kwoty Transport/Dom/Kawiarnie to dane z ćwiczeń (decyzja użytkownika). Punkt „Błędy” usunięty z planu.

## 2026-12-06 – wypytanie o sieciówki („Bez kategorii” w wpisach z banku)

- Pomiar na starym zmyślonym wyciągu ING: sieciówki już rozpoznawane; „Bez kategorii” to przelewy z podpowiedzią tylko w tytule („Wynagrodzenie”, „Czynsz listopad”), małe sklepy i firmy, odsetki. Zgadywanie czytało tylko nazwę.
- **Najpierw nowe, bardziej realistyczne zmyślone wyciągi (ING i Revolut), na nich liczenie przyczyn przed i po zmianach.** *Odrzucone:* prawdziwy wyciąg do policzenia (użytkownik na razie nic nie wrzuca), budowa bez pomiaru.
- **Lista gotowych słów +40–60 sieciówek (sklepy, stacje, apteki, drogerie, sklepy internetowe, subskrypcje).** *Odrzucone:* tylko pamięć poprawek.
- **Gdy nazwa nic nie daje, zgadywanie czyta tytuł przelewu (np. „Czynsz listopad” → Dom).** *Odrzucone:* tylko nazwa.
- **Zmiana kategorii wpisu z banku obejmuje wszystkie wpisy o tej samej uproszczonej nazwie, z paskiem „Cofnij”.** *Odrzucone:* tylko ten wpis i przyszłe (jak dotąd).
- Obejmuje też wpisy, którym wcześniej ręcznie ustawiono inną kategorię – użytkownik: dane są na razie testowe. Pasek „Zmieniono N wpisów”. Podpowiedź z podobnej nazwy i ustawienia listy słów – nie teraz. (założenie)
- Budowa (2026-12-06): gotowe słowa mogą mieć kilka wyrazów („leroy merlin”, „dr max”); wygrywa słowo bliżej początku nazwy, w tym samym miejscu dłuższe („uber eats” → Kawiarnie, „uber” → Transport). Drogerie (Rossmann, Hebe) i sklepy internetowe (Allegro, Amazon, Temu) → Dom; fast food → Kawiarnie, dowozy jedzenia (Uber Eats, Glovo, Wolt, Pyszne) → Jedzenie; Apple, Steam → Rozrywka, Zalando → Dom, „polisa oc” → Transport; „circle” = Circle K; ryzykowne słowa tylko wielowyrazowo („max com”, „costa coffee”, „pizza hut”, „media expert”), a „woda”, „play”, „plus” pominięte („premia” → Wypłata). Lista jest wspólna dla ręcznych wpisów i wyciągów. Tytuł przelewu tylko przy wczytaniu wyciągu i tylko gdy nazwa nic nie daje; poprawka użytkownika dla nazwy (także „Bez kategorii”) wygrywa z tytułem; adres strony z tytułu BLIK też się liczy. (założenie)
- Budowa (2026-12-06): klucz zmiany wstecz to uproszczona nazwa z banku bez wielkich liter i polskich znaków (pusta → surowa nazwa); zmiana nazwy dalej po surowej nazwie; wpisy ręczne bez zmian (tylko ten wpis + pamięć nazwy). Pasek „Zmieniono N wpisów · Cofnij · ×” po zamknięciu panelu wpisu, tylko gdy zmiana objęła inny wpis; „Cofnij” przywraca każdemu poprzednią kategorię i zgadywanie dla nazwy, pomija usunięte. Zbiorcza zmiana z zaznaczenia też obejmuje te same nazwy, ale bez paska. Dwie zmiany w jednym otwartym panelu – „Cofnij” wraca do stanu po pierwszej. (założenie)
- Pomiar (zmyślone `ing-miesiac.csv`, `revolut-miesiac.csv`, test `pomiar_kategorii`): „Bez kategorii” 86% → 18% (ING), 61% → 9% (Revolut), bez błędnych trafień. Zostają: przelewy do ludzi, usługi bez pasującej kategorii (fryzjer, kwiaciarnia, przedszkole, darowizna, odsetki). Poprawione upraszczanie: „UBER *TRIP” → „Uber Trip” (po gwiazdce „trip” / „eats” to usługa, firma zostaje), „P4 SP. Z O.O.” → „P4” (słowo z cyfrą tuż przed formą prawną). (założenie)
- Ogólne słowa lokali (2026-12-06, prośba użytkownika): kawiarnia, cafe, pizzeria, restauracja, bar, bistro, kebab, sushi → Kawiarnie; piekarnia, cukiernia, warzywa, warzywniak → Jedzenie. Całe słowa, więc „Barbara” czy „Cafeteria” nie trafiają. (założenie: dobór dodatkowych słów poza pięcioma z podpowiedzi)

## 2026-12-12 – aktualizacja ze startera 1190ba9 → 7fd1a1f

- Naniesione: `/aktualizuj-projekt` i `/sprawdz-izolacje` podmienione w całości (projekt ich nie zmieniał; aktualizacja liczy pliki na poziomie projektu, raport izolacji w `.izolacja-wynik.md`); w `.gitignore` dopisany `.izolacja-wynik.md`; w `CLAUDE.md` zasada „Gdy coś mam zrobić sam: numerowane kroki…” i propozycje do startera w `.claude/do-startera/` (dopisane do własnej linii projektu o zasadach i skillach, bez dodawania „nigdy do `~/.claude/`”, którego projekt nie miał). (założenie)
- Pominięte: zmiana w `/nowy-projekt` („zaproponuj `/sprawdz-izolacje` tylko na poziomie Izolacja”) – projekt ma własną, krótszą wersję skilla, która `/sprawdz-izolacje` nie proponuje. Nie wróci przy następnej aktualizacji. (założenie)
- Ustawienia (`.claude/settings.json`) bez zmian ze strony wzoru. Usunięty `.starter/` (kopie wzoru i formularza ze startu 2026-11-29, start dawno zakończony). (założenie)

## 2026-12-13 – aktualizacja z centrali 7fd1a1f → 97f09e9

- Naniesione: w `CLAUDE.md` część „Źródła i licencje”, kraj pochodzenia na karcie biblioteki, `HANDOVER.md` sam po commicie zadania, nowy element jak najbliższy podobny, propozycje w `.claude/do-centrali/` (z `cel: projekt`) i ustawienia przez „Wgraj do projektu”; w bramce sprawdzanie stylów (projekt używa CSS – wybór użytkownika: całość, bo używamy CSS); komentarz w `.gitignore`; `.claude/starter-wersja` → `.claude/centrala-wersja`. Edytor wcześniej naniósł 6 plików (skille, narzędzie stylów z listą 199 starych miejsc).
- Pominięte: zmiana nazw w `/nowy-projekt` – projekt ma własną, starszą wersję skilla bez tych zdań; wiersze mapy ze wzoru, których mapa projektu nie ma. Nie wrócą przy następnej aktualizacji. (założenie)

## 2026-12-13 – jedna nazwa: budzet

- **Wszędzie `budzet`: folder projektu `budget-project` → `budzet` (przenosi użytkownik), identyfikator aplikacji `com.example.Budzet` → `pl.budzet.app` (`[bundle] identifier` w `Dioxus.toml`).** Repozytorium `budzet` i folder danych `budzet` już tak się nazywały. *Odrzucone:* sam folder bez identyfikatora; inna nazwa (zmiana repozytorium i folderu Syncthinga).
- Skutek: na telefonie nowa aplikacja obok starej; w nowej raz wybrać folder budżetu, starą odinstalować (dane są w folderze Syncthinga, nie w aplikacji).

## 2026-12-13 – zamykanie paneli od dołu ruchem palca w dół (wypytanie)

- **Wszystkie panele wysuwane od dołu (wpis, „+”, kategorie, duble, limity, zaznaczanie, dzień z kalendarza) zamyka ściągnięcie palcem w dół za górny pas: kreskę i tytuł (ok. 48 px).** Listy i pola w środku działają jak dotąd. *Odrzucone:* łapanie za cały panel (koliduje z przewijaniem list i zaznaczaniem tekstu); gest tylko w „+” i wpisie (niespójne – kreska wszędzie wygląda tak samo).
- Panel jedzie za palcem, zasłona przygasa razem z nim; zamyka się po ⅓ wysokości albo szybkim machnięciu, inaczej wraca. *Odrzucone:* tylko ½ wysokości.
- Zamknięcie jak zasłona i „Wstecz”: niezapisany tekst w „+” znika, klawiatura chowa się z panelem. *Odrzucone:* tekst czekający do ponownego otwarcia; panel z tekstem, który nie daje się ściągnąć.
- Panel nad panelem (np. kategorie nad „+”): ściąga się tylko ten na wierzchu. Tylko palec – na laptopie mysz bez zmian (Esc, zasłona). Przy „ogranicz ruch” bez dojazdu. (punkty 6 i 8 – założenie, potwierdzone w streszczeniu)

## 2026-12-14 – odpowiedzi na ocenę projektu (A–G)

- **Transakcja z wyciągu, która po zaokrągleniu daje 0 zł, jest pomijana przy wczytywaniu (liczona w „Pominięto”).** Zmienia wpis „Kwota 0 zł po zaokrągleniu… też trafia”: takiego wpisu nie dało się edytować. Wpisy 0 zł już zapisane w plikach zostają. *Odrzucone:* przyjmowanie 0 przy edycji.
- **Zwrot (wpływ w kategorii wydatków) zmniejsza wydane w tej kategorii: w limitach, wykresach i „Wydatkach”; nie liczy się do „Wpływów”.** Bilans bez zmian. Szczegóły definicji – w commicie zmiany. *Odrzucone:* zwrot jako zwykły wpływ.
- **Import CSV z linijkami (2026-11-28) zostaje jako pomysł na tablicy (karta k46), nie jest skreślony.**
- **Karta podsumowania miesiąca (Wpływy / Wydatki / Bilans) pokazuje kwoty z „zł”, jak reszta aplikacji.**
- **Podpowiedzi przy polach wpisu: najwyżej jedno krótkie zdanie albo szary tekst w samym polu (placeholder); bez surowych nazw z banku.**
- **Bramka przerywa, gdy brakuje folderu z przykładowymi wyciągami (inaczej testy ING przechodzą bez sprawdzania), i szuka prywatnych danych w dodawanych zmianach (e-mail, ścieżka domowa, numer rachunku i karty).** Bez nowych narzędzi; sprawdzanie licencji i składni skryptów (`cargo-deny`, `node --check` w bramce) – osobno, gdy będzie potrzeba.
- **Prywatny e-mail jako autor commitów zostaje (wybór użytkownika).** Zasada „na GitHuba nic prywatnego” dotyczy treści plików, nie adresu autora. *Odrzucone:* zastępczy adres GitHuba (noreply).
