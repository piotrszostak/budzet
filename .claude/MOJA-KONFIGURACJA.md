# Moja konfiguracja – budzet

Zainstalowano: 2026-11-28 (z paczki, `/instaluj`; źródło paczki i `/instaluj` usunięte 2026-11-28, są w commicie 3af74b5). Następny przegląd: 2026-12-28 (`/przeglad-zasad`).

Wszystko działa tylko w tym projekcie. Skill „sam” Claude włącza, gdy pasuje do zadania; „/nazwa” – tylko na wywołanie.

| Co | Gdzie leży | Co robi | Jak wyłączyć |
| --- | --- | --- | --- |
| `testy-najpierw` (sam) | `.claude/skills/testy-najpierw/` | test logiki przed kodem, pętla czerwony → zielony | usuń folder skilla |
| `naprawa` (sam) | `.claude/skills/naprawa/` | błąd: odtworzenie jedną komendą, zawężenie, hipotezy, test regresji, sprzątanie | usuń folder skilla |
| `engineering` (sam) | `.claude/skills/engineering/` | nazwy, komentarze, podział na odpowiedzialności, ponowne użycie, testy | usuń folder skilla |
| `css-ui` (sam) | `.claude/skills/css-ui/` | układ w CSS, tokeny, stany, dostępność | usuń folder skilla |
| `wypytaj` (sam) | `.claude/skills/wypytaj/` | pytania z rekomendacjami przed zmianą wyglądu lub działania | usuń folder skilla |
| `prototyp` (sam) | `.claude/skills/prototyp/` | 2–3 warianty do przeklikania w `_prototyp/` (poza gitem) | usuń folder skilla |
| `drawing-board` (sam) | `.claude/skills/drawing-board/` | brief dla agenta od makiet; przy przeprojektowaniu spis funkcji | usuń folder skilla |
| `user-roleplay` (sam) | `.claude/skills/user-roleplay/` | persony przechodzą aplikację po zrzutach ekranu, raport UX | usuń folder skilla |
| `na-telefonie` (sam) | `.claude/skills/na-telefonie/` + sekcja „Telefon” w `CLAUDE.md` | sprawdzenie dotyku i płynności na prawdziwym telefonie | usuń folder skilla i sekcję |
| `nie-rozumiem` (/nazwa) | `.claude/skills/nie-rozumiem/` | ostatnia wiadomość jeszcze raz, prościej | usuń folder skilla |
| `one-by-one` (sam) | `.claude/skills/one-by-one/` | wynik albo problem po jednym elemencie na wiadomość | usuń folder skilla |
| `terminal-walkthrough` (sam) | `.claude/skills/terminal-walkthrough/` | zmiany w systemie po jednej komendzie, którą uruchamiasz Ty | usuń folder skilla |
| `przekazanie` (/nazwa) | `.claude/skills/przekazanie/` | notatka `HANDOVER.md` dla następnej sesji | usuń folder skilla |
| `przeglad-zasad` (/nazwa) | `.claude/skills/przeglad-zasad/` | przegląd zasad, skilli i automatów, aktualizacja tej mapy | usuń folder skilla |
| `nowy-projekt` (/nazwa) | `.claude/skills/nowy-projekt/` | bramka przed commitem, `.gitignore`, dziennik decyzji, podgląd | usuń folder skilla |
| `post-mortem` (sam) | `.claude/skills/post-mortem/`; wyniki w `~/.claude/post-mortem/` | analiza ostatnich sesji → propozycje skilli, zasad, automatów | usuń folder skilla |
| Zasady pracy | `CLAUDE.md` (części „Jak ze mną pracować” i „Praca z kodem”) | styl rozmowy, karty decyzji, małe kroki z commitem, dziennik decyzji | usuń linię albo część z `CLAUDE.md` |
| Blokada gita | `.claude/hooks/blokada-gita.js` + wpis `PreToolUse` w `.claude/settings.json` | zatrzymuje push, `reset --hard`, kasowanie zmian, nadpisywanie gałęzi, `stash clear`, `rebase`, `--no-verify`; od 2026-12-01 wolno `branch -D`, `stash drop`, `worktree remove --force` | usuń wpis `PreToolUse` z `.claude/settings.json` |
| Izolacja | `.claude/settings.json` (`./zabezpiecz-projekt` ze startera, 2026-11-29) | sandbox dla Basha, odczyt i zapis tylko w projekcie, zakaz terminala/Chrome/pulpitu, sieć: rejestry pakietów | starter: `./edytor`, zakładka Uprawnienia |
| Bez podpisu Claude | klucz `attribution` w `.claude/settings.json` | commity i PR bez `Co-Authored-By: Claude` i „Generated with Claude Code” | usuń klucz `attribution` |
| Bramka przed commitem | `.githooks/pre-commit` (włącza ją `git config core.hooksPath .githooks`, robi to każde `./zbuduj`) | zatrzymuje commit z sekretami, z plikiem ponad 5 MB, z niedodanymi plikami kodu albo gdy `./zbuduj sprawdz` nie przechodzi; przy pliku `.css` w commicie nowy kolor, odstęp albo zaokrąglenie wpisane na sztywno zamiast zmiennej (`narzedzia/style-zmienne.js`, stare miejsca w `narzedzia/style-wyjatki.txt`) | `git config --unset core.hooksPath` |
| Wersja centrali | `.claude/centrala-wersja` | commit centrali, z którego pochodzi wzór; od niego aktualizacja liczy zmiany | usuń plik (aktualizacje z centrali przestaną działać) |
| Źródła i licencje | `CLAUDE.md`, część „Źródła i licencje” | tylko open source, europejskie przy podobnych, grafiki z domeny publicznej, bez płatnych usług | usuń linię albo część |
| Narzędzia do budowania | `narzedzia/Containerfile`, skrypt `zbuduj`; obraz, SDK Androida i biblioteki w `~/.cache/budzet-narzedzia/` | Rust, dx, Java, SDK Androida w kontenerze Podmana zamiast w systemie; kontener bez sieci (poza komendami z „pobierz”), telemetria dx i narzędzi Google wyłączona; komendy z siecią wypisują raport połączeń (`logi/`) | `./zbuduj usun-narzedzia` |

Ogólne zasady, skille i automaty: `~/.claude/MOJA-KONFIGURACJA.md`.

## Zmiany

- 2026-11-29: jedna gałąź `main` wysyłana wprost na GitHub (bez gałęzi `github`, stara historia usunięta); bramka odrzuca pliki ponad 5 MB; zasada o prywatnych danych sprawdza każdy dodawany plik. Wpis o gałęzi `github` z tego dnia nieaktualny.

- 2026-11-29: w `CLAUDE.md` (Pułapki) wysyłanie na GitHub: gałąź `github` (commit z drzewem `main`), push `git push origin github:main`, nigdy `main`.

- 2026-11-29: wyjątek `adb *` w `sandbox.excludedCommands` (`.claude/settings.json`, wpisał użytkownik) – Claude steruje telefonem przez USB; w `CLAUDE.md` (część „Telefon”) nazwa aplikacji, folder budżetu na telefonie i `adb` tylko w prostej postaci. Wyłączenie: usuń `"adb *"` z listy.
- 2026-12-06: zgoda na `zrzut.sh` nie działała, bo `ask` `Edit(/narzedzia/**)` wygrywa z `allow`. Teraz `allow` `Edit(/narzedzia/zrzut.sh)`, a w `ask` pozostałe pliki `narzedzia/` wymienione po nazwie (`Containerfile`, `polaczenia.py`, `README.md`); nowy plik w `narzedzia/` trzeba tam dopisać. Edycja tylko narzędziem Edit – sandbox nadal blokuje zapis z Basha (`sed -i`). Skrypt i tak idzie w kontenerze bez sieci.
- 2026-12-05: zgoda `Edit(narzedzia/zrzut.sh)` w `permissions.allow` (`.claude/settings.json`, wpisał użytkownik) – Claude zmienia scenariusz zrzutów bez pytania. Wyłączenie: usuń wpis z listy.

- 2026-11-29: w `CLAUDE.md` (pułapka o zsh) dopisek: wzorce z `*` w argumentach brać w cudzysłów (post-mortem: `zsh-gwiazdka`).

- 2026-11-29: w `CLAUDE.md` (część „Praca z kodem”) zasada: własne pliki robocze (szkice, makiety, stare wersje, pozostałości instalacji) Claude usuwa sam na końcu etapu i wymienia w raporcie; pliki użytkownika i rzeczy odłożone w planie zostają (post-mortem: `smieci-po-pracy`).

- 2026-11-29: w `CLAUDE.md` (część „O projekcie”) import `@HANDOVER.md` – notatka przekazania wczytuje się w każdej sesji bez polecenia; wyłączenie: usuń tę linię (post-mortem: `handover-recznie`).

- 2026-11-29: w `CLAUDE.md` (część „Jak ze mną pracować”) zasada: samo „dalej” / „kontynuuj” = przerwany krok albo następny punkt z `docs/plan-rozwoju.md`; podpowiedzi tylko na odpowiedź (post-mortem: `dalej-bez-tresci`).

- 2026-11-29: w `CLAUDE.md` (część „Jak ze mną pracować”, linia o subagentach) decyzja o podziale na subagentów jawnie, jedną linią przed pierwszą pracą w zadaniu (post-mortem: `subagenci-przypominani`). W `~/.claude/CLAUDE.md` `effort: high` → `effort: medium` zmienia użytkownik.

- 2026-11-29: podagenci na Opus 5.5 z `effort: medium` (wcześniej `high`) – linia w `CLAUDE.md`, część „Jak ze mną pracować”.
- 2026-11-29: w `CLAUDE.md` (część „O projekcie”) odnośnik do planu rozwoju `docs/plan-rozwoju.md`.
- 2026-11-29: w `CLAUDE.md` dwie pułapki: typ pliku przy zakładaniu w SAF, podagent w worktree bez `git stash`.
- 2026-11-29: w `CLAUDE.md` pułapka o `.gradle/` w gicie zastąpiona: `.gradle/`, `.kotlin/`, `.android/` poza gitem.
- 2026-11-29: w `CLAUDE.md` („Praca z kodem”) zasada: nic prywatnego na GitHuba, przeszukanie przed gałęzią `github`.
- 2026-11-30: w `CLAUDE.md` (pułapka o prawdziwych wyciągach) dopisek: wstęp CSV z ING ma imię, nazwisko i adres – pól nie wypisywać nawet z maskowaniem, tylko `grep -c`.
- 2026-11-30: w `CLAUDE.md` pułapka o prawdziwych wyciągach: usunięte, do prób zmyślone przykłady w `przyklady/wyciagi/`.
- 2026-11-30: w `CLAUDE.md` pułapka: dwie sesje w jednym folderze dzielą indeks gita (commit zabiera cudze dodane pliki, `git stash` zabiera zmiany drugiej sesji).
- 2026-11-30: w `CLAUDE.md` (pułapka o wyciągach): zmyślone przykłady tylko na dysku, testy je pomijają bez folderu.
- 2026-11-30: w `CLAUDE.md` („Telefon”): po instalacji APK pytania Google (Play Protect) – zawsze „Nie wysyłaj”.
- 2026-11-30: w `CLAUDE.md` dwie pułapki: `onscroll` w Dioxusie zacina na telefonie; `touch-action` na każdej przewijanej karcie.

- 2026-12-13: w `CLAUDE.md` tablica zadań (kanban na claude.ai) – adres w „O projekcie”; „dalej” bierze kartę z „W toku” / „Do zrobienia”; Claude przenosi karty i dopisuje nowe; czyta tylko część strony z kartami (ok. 3 tys. tokenów zamiast 8–10 tys.). Wyłączenie: usuń adres i zasadę „Tablica zadań”, przywróć „dalej” z `docs/plan-rozwoju.md`.

- 2026-12-01: Claude obsługuje gita poza `git push` (karta: „Sprzątanie i scalanie”). Blokada gita puszcza `branch -D`, `stash drop` i `worktree remove --force`; w `sandbox.excludedCommands` (wpisał użytkownik) `git worktree remove *`, `git worktree prune`, `git merge *`, `git config --remove-section *`. Dalej zablokowane: push, kasowanie niezapisanych zmian, przepisywanie historii, czyszczenie reflogu, omijanie bramki. Wyłączenie: cofnij zmianę w `.claude/hooks/blokada-gita.js` (git) i usuń te cztery wpisy z listy.

## Zmiany z edytora

- 2026-12-17: aktualizacja z centrali 97f09e9 → 9ec884a, naniesione proste zmiany: 1 (dla agenta zostały: 3)

- 2026-12-16: aktualizacja z centrali 97f09e9 → c69a011, naniesione proste zmiany: 1 (dla agenta zostały: 2)

- 2026-12-13: aktualizacja z centrali 7fd1a1f → 5f42e77, naniesione proste zmiany: 6 (dla agenta zostały: 5)
- 2026-12-13: agent naniósł pozostałe 5 (zasady w `CLAUDE.md`, style w bramce, `.gitignore`, `.claude/centrala-wersja`); `/nowy-projekt` pominięty

- 2026-12-05: skill sprawdz-izolacje: ze wzoru do budget-project
