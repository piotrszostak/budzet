#!/usr/bin/env bash
# Zrzuty ekranu apki w wirtualnym ekranie (uruchamia `./zbuduj zrzut` w kontenerze bez sieci).
# Wynik: target/zrzuty/*.png
set -euo pipefail

PROGRAM=$(find target/dx -type f -executable -path '*release/linux/app/*' -name budzet | head -1)
KATALOG=target/zrzuty
TELEFON=(375 812)
KOMPUTER=(1024 700)

main() {
    rm -rf "$KATALOG" && mkdir -p "$KATALOG"
    Xvfb :99 -screen 0 1280x900x24 -nolisten tcp &
    export DISPLAY=:99
    # Kontener jest odcięty od sieci; WebKit nie umie w nim stawiać własnej piaskownicy ani GPU.
    export WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1 WEBKIT_DISABLE_COMPOSITING_MODE=1 LIBGL_ALWAYS_SOFTWARE=1
    sleep 1
    # Najpierw ciemny motyw (jak na telefonie użytkownika): WebKit bierze „prefers-color-scheme”
    # z motywu GTK. Potem jasny, z nazwami plików bez przedrostka.
    PRZEDROSTEK=ciemny- GTK_THEME=Adwaita:dark scenariusz
    PRZEDROSTEK= scenariusz
    echo "Zrzuty: $(ls "$KATALOG"/*.png | tr '\n' ' ')"
}

scenariusz() {
    # Ustawienia i folder budżetu tylko na czas zrzutów.
    DANE=$(mktemp -d)
    export XDG_CONFIG_HOME="$DANE/konfiguracja"
    "$PROGRAM" >"$KATALOG/program.log" 2>&1 &
    PID=$!
    OKNO=$(czekaj_na_okno)
    ustaw_rozmiar "${TELEFON[@]}" && zrzut telefon-wybor-folderu
    kliknij 110 310 && kliknij 60 202 && zrzut telefon-lista-folderow
    zamknij_program
    mkdir -p "$XDG_CONFIG_HOME/budzet" "$DANE/Budzet"
    printf 'folder = %s\nurzadzenie = zrzuty\n' "$DANE/Budzet" >"$XDG_CONFIG_HOME/budzet/ustawienia.txt"
    "$PROGRAM" >>"$KATALOG/program.log" 2>&1 &
    PID=$!
    OKNO=$(czekaj_na_okno)

    ustaw_rozmiar "${KOMPUTER[@]}" && zrzut komputer-pusty
    ustaw_rozmiar "${TELEFON[@]}" && zrzut telefon-pusty

    # „+” jest tylko na ekranie Wpisy.
    kliknij 187 62 && sleep 0.5
    kliknij $((TELEFON[0] - 44)) $((TELEFON[1] - 44))
    wpisz "39 biedra" && zrzut telefon-blad
    xdotool windowfocus --sync "$OKNO" key ctrl+a
    wpisz "39, biedra, na weekend" && zrzut telefon-panel
    zatwierdz
    kliknij $((TELEFON[0] - 44)) $((TELEFON[1] - 44))
    wpisz "+6000, wyplata, 25.11" && zatwierdz
    kliknij 68 62 && sleep 0.5
    zrzut telefon-podsumowanie
    kliknij 187 62 && sleep 0.5 && zrzut telefon-lista
    kliknij 306 62 && sleep 0.5 && zrzut telefon-wykres
    kliknij 187 62 && sleep 0.5
    # Kategoria w panelu nowego wpisu: „paczkomat” → Dom i zapamiętanie.
    kliknij $((TELEFON[0] - 44)) $((TELEFON[1] - 44))
    wpisz "12, paczkomat" && kliknij 140 647 && zrzut telefon-panel-wybor
    kliknij 280 556 && zatwierdz
    kliknij $((TELEFON[0] - 44)) $((TELEFON[1] - 44))
    wpisz "7, paczkomat" && zrzut telefon-kategoria-zapamietana
    xdotool windowfocus --sync "$OKNO" key Escape && sleep 0.5
    kliknij $((TELEFON[0] - 44)) $((TELEFON[1] - 44))
    wpisz "45, kwiaty, 30.10" && zatwierdz
    zrzut telefon-inny-miesiac
    ustaw_rozmiar "${KOMPUTER[@]}" && zrzut komputer-lista
    # Dotknięcie pastylki w wierszu otwiera ten sam panel wpisu co reszta wiersza (na komputerze:
    # w wirtualnym ekranie panel otwarty nad kartami przewijanymi w bok – telefon – zamraża obraz okna).
    kliknij 636 28 && zrzut komputer-listopad
    kliknij 79 190 && zrzut komputer-wiersz-pastylka
    xdotool windowfocus --sync "$OKNO" key Escape && sleep 0.5
    # Filtr listy pastylką (tu „Wypłata”) i klawisz N = nowy wpis.
    kliknij 182 145 && zrzut komputer-filtr
    kliknij 182 145
    xdotool windowfocus --sync "$OKNO" key n && sleep 0.5 && zrzut komputer-klawisz-n
    xdotool windowfocus --sync "$OKNO" key Escape && sleep 0.5
    # Animacja panelu w połowie: wysuwanie i chowanie (0,2 s).
    xdotool windowfocus --sync "$OKNO" key n && sleep 0.06 && zrzut komputer-panel-wysuwa
    sleep 0.5
    xdotool windowfocus --sync "$OKNO" key Escape && sleep 0.13 && zrzut komputer-panel-chowa
    sleep 0.5 && zrzut komputer-panel-schowany
    # Po ponownym otwarciu wpisy, poprawki i limity wracają z pliku.
    zamknij_program
    "$PROGRAM" >>"$KATALOG/program.log" 2>&1 &
    PID=$!
    OKNO=$(czekaj_na_okno)
    ustaw_rozmiar "${KOMPUTER[@]}" && zrzut komputer-po-ponownym-otwarciu
    kliknij 962 476 && zrzut komputer-limity-panel
    # Dotknięcie pola limitu zaznacza całą kwotę, więc wpisana zastępuje starą – niezależnie od tego,
    # gdzie trafi palec: puste miejsce z lewej (Transport), pastylka (Dom), za kwotą (Kawiarnie).
    kliknij 660 256 && wpisz "600"
    kliknij 310 307 && wpisz "2000"
    kliknij 748 358 && wpisz "120" && zrzut komputer-limity-wpisane
    # Drugie dotknięcie już tylko stawia kursor (tu za kwotą), więc można dopisać cyfrę.
    kliknij 748 409 && zrzut komputer-limity-zaznaczone
    kliknij 748 409 && wpisz "5"
    kliknij 711 549 && sleep 0.5
    sprawdz_limit Transport 600 && sprawdz_limit Dom 2000 && sprawdz_limit Kawiarnie 120 && sprawdz_limit Rozrywka 2005
    # Wpis z „telefonu” przyniesiony przez synchronizację przy otwartej aplikacji: widać go po ≤5 s.
    # Do tego dwa wpisy z wyciągu z tą samą nazwą z banku (opis w notatce).
    DZIS=$(date +%F)
    # Czas zmian z „telefonu”: godzinę temu (UTC). Stała godzina (było 12:00) przed południem
    # leżała w przyszłości i przykrywała późniejsze zmiany z aplikacji (scalanie bierze nowszą).
    TELEFON_CZAS=$(date -u -d '-1 hour' +%Y-%m-%dT%H:%M)
    {
        printf 'budzet 2\nwpis t1-telefon %s -33 "zabka z telefonu" "Jedzenie" @%s:00.000Z\n' "$DZIS" "$TELEFON_CZAS"
        printf 'wpis ing-1 %s -42 "Lidl Testowa Zmyslonowo" "Jedzenie" "LIDL TESTOWA ZMYSLONOWO · Płatność kartą 27.11.2026 Nr karty 1111xx0000 · −42,37 zł" wyciag=ing-x @%s:01.000Z\n' "$DZIS" "$TELEFON_CZAS"
        printf 'wpis ing-2 %s -9 "Lidl Testowa Zmyslonowo" "Jedzenie" "LIDL TESTOWA ZMYSLONOWO · Płatność kartą · −9,10 zł" wyciag=ing-x @%s:02.000Z\n' "$DZIS" "$TELEFON_CZAS"
    } >"$DANE/Budzet/telefon.txt"
    sleep 6 && zrzut komputer-po-synchronizacji
    # Dotknięty wpis z wyciągu: opis z banku i poprawa nazwy dla wszystkich z tą nazwą z banku.
    kliknij 625 527
    # Trzeci wiersz (y≈337): nad wpisami z wyciągu są „paczkomat” i „biedra” – nowsze, z aplikacji.
    kliknij 300 337 && zrzut komputer-wpis-otwarty
    ustaw_rozmiar "${TELEFON[@]}" && zrzut telefon-wpis-otwarty
    ustaw_rozmiar "${KOMPUTER[@]}"
    # Edycja całą linijką: nowa nazwa dla wszystkich, komentarz nad opisem z banku tylko tutaj.
    xdotool windowfocus --sync "$OKNO" key ctrl+a && wpisz "9, Lidl, na zakupy" && zrzut komputer-wpis-linijka
    zatwierdz
    zrzut komputer-nazwa-poprawiona
    # Kategoria z pastylki w panelu wpisu: wybór, zapis od razu, panel zostaje otwarty.
    kliknij 300 337 && kliknij 114 514 && zrzut komputer-wpis-kategoria-wybor
    # Panel wpisu z banku jest wyższy (opis z banku): pastylka y≈514, rząd wyboru y≈468, „Dom” x≈287.
    kliknij 287 468 && zrzut komputer-wpis-kategoria-zmieniona
    kliknij 500 20
    # Plik wrzucony do „Wyciągi” wczytuje się sam (≤5 s) i trafia do „Wyciągi/Wczytane”;
    # plik, który nie jest wyciągiem, zostaje na miejscu z komunikatem.
    # Zmyślone wyciągi są tylko na dysku (poza gitem); bez nich ten zrzut pokaże sam błędny plik.
    if [ -f przyklady/wyciagi/ing.csv ]; then
        cp przyklady/wyciagi/ing.csv "$DANE/Budzet/Wyciągi/Lista_transakcji.csv"
    fi
    printf 'to nie wyciąg\n' >"$DANE/Budzet/Wyciągi/notatka.txt"
    sleep 6 && zrzut komputer-wyciag-z-folderu
    ustaw_rozmiar "${TELEFON[@]}" && zrzut telefon-wyciag-z-folderu
    # Wykresy miesiąca z wpisami z dziś: karta kategorii z przełącznikiem, pod nią kalendarz.
    # Najpierw zamknięcie komunikatu o „notatka.txt”, który przesuwa zakładki w dół.
    kliknij 335 31 && kliknij 306 62 && sleep 0.5 && zrzut telefon-wykres-pierscien
    kliknij 292 162 && zrzut telefon-wykres-slupki
    kliknij 82 162
    przewin 187 500 10 && zrzut telefon-wykres-kalendarz
    ustaw_rozmiar "${KOMPUTER[@]}"
    # Po przewinięciu na dół położenie kart zależy od liczby tygodni w miesiącu i wydatków:
    # współrzędne z grudnia 2026 (5 tygodni); w innym miesiącu sprawdź je na zrzucie.
    przewin 830 500 10 && zrzut komputer-wykres
    kliknij 829 200 && zrzut komputer-wykres-paski
    kliknij 930 200 && zrzut komputer-wykres-slupki
    kliknij 728 200
    # Dzisiejszy dzień kalendarza (są w nim wpisy z „telefonu”) otwiera panel z wydatkami dnia;
    # pole liczone z daty: kolumna od poniedziałku, pola co 44 px od środka pierwszego (697, 564).
    local pole=$(( $(date -d "$(date +%Y-%m-01)" +%u) - 1 + $(date +%-d) - 1 ))
    kliknij $((697 + 44 * (pole % 7))) $((564 + 44 * (pole / 7))) && zrzut komputer-panel-dnia
    # Wydatek z panelu dnia: szczegóły bez edycji; Escape wraca do panelu dnia.
    kliknij 300 580 && zrzut komputer-szczegoly-z-dnia
    ustaw_rozmiar "${TELEFON[@]}" && zrzut telefon-szczegoly-z-dnia
    ustaw_rozmiar "${KOMPUTER[@]}"
    xdotool windowfocus --sync "$OKNO" key Escape && sleep 0.5 && zrzut komputer-panel-dnia-po-szczegolach
    xdotool windowfocus --sync "$OKNO" key Escape && sleep 0.5 && zrzut komputer-panel-dnia-zamkniety
    # „Największe wydatki”: „biedra” (z komentarzem) otwiera szczegóły bez edycji.
    przewin 830 500 10 && przewin 830 500 10
    kliknij 720 385 && zrzut komputer-szczegoly-najwiekszy
    xdotool windowfocus --sync "$OKNO" key Escape && sleep 0.5
    # Duble: z „telefonu” przychodzą wpisy z wyciągu podobne do ręcznych („biedra” 39 zł z dziś,
    # „zabka z telefonu” 33 zł). Na końcu scenariusza, bo pasek nad listą przesuwa wiersze.
    local wczoraj
    wczoraj=$(date -d yesterday +%F)
    {
        printf 'wpis ing-3 %s -40 "Biedronka" "Zakupy" "BIEDRONKA 1234 TESTOWO · −39,99 zł" wyciag=ing-x @%s:03.000Z\n' "$wczoraj" "$TELEFON_CZAS"
        printf 'wpis ing-4 %s -34 "Żabka" "Jedzenie" "ŻABKA Z0000 TESTOWO · −33,50 zł" wyciag=ing-x @%s:04.000Z\n' "$DZIS" "$TELEFON_CZAS"
    } >>"$DANE/Budzet/telefon.txt"
    sleep 6
    xdotool mousemove --window "$OKNO" 300 400 click --repeat 10 4 && sleep 0.5
    zrzut komputer-duble-pasek
    ustaw_rozmiar "${TELEFON[@]}" && kliknij 187 62 && sleep 0.5 && zrzut telefon-duble-pasek
    # Panel przeglądu klikany w rozmiarze komputera (pułapka z panelem nad kartami w CLAUDE.md).
    ustaw_rozmiar "${KOMPUTER[@]}"
    kliknij 300 152 && zrzut komputer-duble-panel
    ustaw_rozmiar "${TELEFON[@]}" && zrzut telefon-duble-panel
    ustaw_rozmiar "${KOMPUTER[@]}"
    # „Ten sam” (żabka), „Różne” (biedra), potem „Cofnij” ostatniej decyzji.
    kliknij 762 649 && zrzut komputer-duble-ten-sam
    kliknij 260 649 && zrzut komputer-duble-przejrzane
    ustaw_rozmiar "${TELEFON[@]}" && zrzut telefon-duble-przejrzane
    ustaw_rozmiar "${KOMPUTER[@]}"
    kliknij 973 588 && zrzut komputer-duble-cofniete
    xdotool windowfocus --sync "$OKNO" key Escape && sleep 0.5 && zrzut komputer-duble-zamkniete
    # Propozycje limitów: listopadowe wydatki z „telefonu” (zmyślone), potem „Edytuj” limitów.
    {
        printf 'wpis t2-telefon 2026-11-10 -912 "zakupy" "Jedzenie" @%s:05.000Z\n' "$TELEFON_CZAS"
        printf 'wpis t3-telefon 2026-11-12 -64 "kawa" "Kawiarnie" @%s:06.000Z\n' "$TELEFON_CZAS"
    } >>"$DANE/Budzet/telefon.txt"
    sleep 6
    kliknij 962 476 && zrzut komputer-limity-propozycje
    ustaw_rozmiar "${TELEFON[@]}" && zrzut telefon-limity-propozycje
    ustaw_rozmiar "${KOMPUTER[@]}"
    kliknij 470 205 && zrzut komputer-limity-propozycja-wpisana
    xdotool windowfocus --sync "$OKNO" key Escape && sleep 0.5
    # Usuwanie: „Usuń” w panelu wpisu (górny wpis „Lidl” z wyciągu), pasek „Usunięto … · Cofnij”, „Cofnij”.
    kliknij 300 272 && zrzut komputer-usun-panel
    kliknij 60 650 && zrzut komputer-usuniety
    ustaw_rozmiar "${TELEFON[@]}" && zrzut telefon-usuniety
    ustaw_rozmiar "${KOMPUTER[@]}"
    kliknij 182 656 && zrzut komputer-usuniecie-cofniete
    # Zaznaczanie: kratki przy dwóch wpisach, pasek „✕ 2 zaznaczone · Usuń” u góry.
    kliknij 52 282 && kliknij 52 338 && zrzut komputer-zaznaczone
    ustaw_rozmiar "${TELEFON[@]}" && zrzut telefon-zaznaczone
    ustaw_rozmiar "${KOMPUTER[@]}"
    # Górny pasek zaznaczania (komputer): „Usuń” x≈742, „Kategoria” x≈838, „Ten sam” x≈949.
    kliknij 742 29 && zrzut komputer-zaznaczone-usuniete
    kliknij 200 656 && zrzut komputer-zaznaczone-cofniete
    # Kategoria dla zaznaczonych: panel z wyborem, wybór zapisuje i kończy zaznaczanie.
    kliknij 52 282 && kliknij 52 338 && zrzut komputer-kategoria-pasek
    ustaw_rozmiar "${TELEFON[@]}" && zrzut telefon-kategoria-pasek
    ustaw_rozmiar "${KOMPUTER[@]}"
    kliknij 838 29 && zrzut komputer-kategoria-panel
    # „Dom” w pierwszym rzędzie wyboru (pod nim rząd „+ Nowa kategoria · Edytuj kategorie”).
    kliknij 287 584 && zrzut komputer-kategoria-zmieniona
    # „Ten sam” z zaznaczenia: ręczny „biedra” + „Biedronka” z banku, pasek „Połączono … · Cofnij”.
    kliknij 52 338 && kliknij 52 591 && zrzut komputer-ten-sam-zaznaczone
    ustaw_rozmiar "${TELEFON[@]}" && zrzut telefon-ten-sam-zaznaczone
    ustaw_rozmiar "${KOMPUTER[@]}"
    kliknij 949 29 && zrzut komputer-ten-sam-polaczone
    kliknij 357 656 && zrzut komputer-ten-sam-cofniete
    # Własna kategoria z wyboru w panelu „+” (telefon): panel nowej kategorii nad panelem wpisu,
    # po zapisie kategoria od razu wybrana dla wpisu. „+ Nowa kategoria” x≈88 pod pastylkami.
    ustaw_rozmiar "${TELEFON[@]}"
    kliknij $((TELEFON[0] - 44)) $((TELEFON[1] - 44))
    wpisz "8, karma" && kliknij 140 647
    kliknij 88 647 && sleep 0.5 && zrzut telefon-kategoria-nowa
    wpisz "Zwierzęta" && zrzut telefon-kategoria-nowa-nazwa
    zatwierdz && sleep 0.5 && zrzut telefon-kategoria-nowa-wybrana
    # Po zamknięciu panelu kategorii pole wpisu nie ma kursora – zapis przyciskiem „Zapisz”.
    kliknij 187 704 && zrzut telefon-kategoria-nowa-wpis
    ustaw_rozmiar "${KOMPUTER[@]}" && zrzut komputer-kategoria-nowa-wpis
    # „✎ Edytuj kategorie” z wyboru w panelu „+” (telefon).
    ustaw_rozmiar "${TELEFON[@]}"
    kliknij $((TELEFON[0] - 44)) $((TELEFON[1] - 44))
    wpisz "5, xyz" && kliknij 140 647 && zrzut telefon-kategoria-wybor-z-nowa
    kliknij 92 647 && sleep 0.5 && zrzut telefon-kategorie-lista
    # Lista: wiersze co 52 px od „Jedzenie” y≈283 („Kawiarnie” 438, „Zwierzęta” 646).
    kliknij 187 438 && sleep 0.5 && zrzut telefon-kategoria-edycja
    ustaw_rozmiar "${KOMPUTER[@]}" && zrzut komputer-kategoria-edycja
    ustaw_rozmiar "${TELEFON[@]}"
    kliknij 187 323 && xdotool windowfocus --sync "$OKNO" key ctrl+a
    wpisz "Kawa i ciastka" && zatwierdz && sleep 0.5 && zrzut telefon-kategorie-lista-po-zmianie
    kliknij 187 646 && sleep 0.5 && kliknij 55 763 && sleep 0.5 && zrzut telefon-kategoria-przenies
    # Przeniesienie do „Jedzenie”, usunięcie; po zamknięciu panelu „+” pasek z „Cofnij”.
    kliknij 70 567 && kliknij 233 762 && sleep 0.5
    kliknij 187 150 && sleep 0.5 && zrzut telefon-kategoria-usunieta
    kliknij 211 755 && zrzut telefon-kategoria-przywrocona
    # Przeciąganie uchwytem ≡ (x≈26): „Zwierzęta” (y≈646) na górę listy (y≈283).
    kliknij $((TELEFON[0] - 44)) $((TELEFON[1] - 44))
    wpisz "6, xyz" && kliknij 140 647 && kliknij 92 647 && sleep 0.5
    xdotool mousemove --window "$OKNO" 26 646 mousedown 1 && sleep 0.2
    xdotool mousemove --window "$OKNO" 26 560 && sleep 0.1
    xdotool mousemove --window "$OKNO" 26 420 && sleep 0.3 && zrzut telefon-kategorie-przeciaganie
    xdotool mousemove --window "$OKNO" 26 290 mouseup 1 && sleep 0.8 && zrzut telefon-kategorie-po-przeciagnieciu
    ustaw_rozmiar "${KOMPUTER[@]}" && zrzut komputer-kategorie-po-przeciagnieciu
    # Zmiana kategorii wpisu z banku obejmuje wpisy o tej samej uproszczonej nazwie („Zabka”
    # z różnych sklepów, także „Żabka” wyżej); po zamknięciu panelu pasek „Zmieniono N wpisów · Cofnij”.
    xdotool windowfocus --sync "$OKNO" key Escape && sleep 0.5
    kliknij 500 20 && sleep 0.5
    {
        printf 'wpis ing-5 %s -5 "Zabka" "Jedzenie" "ZABKA Z1234 K.1 LODZ · Płatność kartą · −5,00 zł" wyciag=ing-x @%s:05.000Z\n' "$DZIS" "$TELEFON_CZAS"
        printf 'wpis ing-6 %s -8 "Zabka" "Kawiarnie" "ZABKA Z999 WARSZAWA · Płatność kartą · −8,00 zł" wyciag=ing-x @%s:06.000Z\n' "$DZIS" "$TELEFON_CZAS"
    } >>"$DANE/Budzet/telefon.txt"
    sleep 6 && zrzut komputer-zabki
    # Lista „dziś”: „Zabka” (Kawa i ciastka) y≈449, „Zabka” (Jedzenie) y≈504.
    kliknij 300 504 && zrzut komputer-zabka-panel
    kliknij 119 514 && zrzut komputer-zabka-wybor
    # „Dom” w pierwszym rzędzie wyboru; pasek widać po zamknięciu panelu wpisu.
    kliknij 410 468 && zrzut komputer-zabka-kategoria-zmieniona
    kliknij 500 20 && sleep 0.5 && zrzut komputer-zabki-pasek
    ustaw_rozmiar "${TELEFON[@]}" && zrzut telefon-zabki-pasek
    ustaw_rozmiar "${KOMPUTER[@]}"
    # „Cofnij” (x≈211): każdy wpis wraca do swojej poprzedniej kategorii.
    kliknij 211 656 && zrzut komputer-zabki-cofniete
    cp "$DANE/Budzet/zrzuty.txt" "$KATALOG/${PRZEDROSTEK}dane-zrzuty.txt"
    ls -R "$DANE/Budzet" >"$KATALOG/${PRZEDROSTEK}folder-budzetu.txt"
    zamknij_program
}

# Ostatni zapisany limit kategorii w pliku budżetu; inna kwota = błąd scenariusza.
sprawdz_limit() {
    local zapisana
    zapisana=$(grep "^limit [0-9-]* \"$1\" " "$DANE/Budzet/zrzuty.txt" | tail -1 | cut -d' ' -f4)
    if [ "$zapisana" != "$2" ]; then
        echo "Błąd: limit $1 = $zapisana, oczekiwano $2" >&2
        zamknij_program
        exit 1
    fi
}

zamknij_program() {
    kill "$PID" 2>/dev/null || true
    wait "$PID" 2>/dev/null || true
}

czekaj_na_okno() {
    for _ in $(seq 1 60); do
        if xdotool search --name 'Budżet' 2>/dev/null | head -1 | grep .; then return; fi
        sleep 0.5
    done
    echo "Okno apki się nie pojawiło. Log: $KATALOG/program.log" >&2
    exit 1
}

ustaw_rozmiar() {
    xdotool windowmove "$OKNO" 0 0 windowsize "$OKNO" "$1" "$2"
    sleep 1
}

kliknij() {
    xdotool mousemove --window "$OKNO" "$1" "$2" click 1
    sleep 0.5
}

# Przewinięcie kółkiem myszy w dół: x, y, liczba ząbków.
przewin() {
    xdotool mousemove --window "$OKNO" "$1" "$2" click --repeat "$3" 5
    sleep 0.5
}

# WebKit pomija klawisze wysłane wprost do okna (--window), więc najpierw fokus, potem zwykłe pisanie.
wpisz() {
    xdotool windowfocus --sync "$OKNO" type --delay 60 "$1"
    sleep 0.5
}

# Bez przerwy kliknięcie zaraz po zamknięciu panelu bywało gubione (zrzut bez wpisu albo bez panelu).
zatwierdz() {
    xdotool windowfocus --sync "$OKNO" key Return
    sleep 0.5
}

zrzut() {
    import -window "$OKNO" "$KATALOG/$PRZEDROSTEK$1.png"
}

main
