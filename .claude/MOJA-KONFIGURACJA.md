# Moja konfiguracja – budget-project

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
| Blokada gita | `.claude/hooks/blokada-gita.js` + wpis `PreToolUse` w `.claude/settings.json` | zatrzymuje push, `reset --hard`, kasowanie zmian, `branch -D`, `rebase`, `--no-verify` | usuń wpis `PreToolUse` z `.claude/settings.json` |
| Formatowanie po edycji | `.claude/hooks/formatuj.js` + wpis `PostToolUse` w `.claude/settings.json` | Prettier na pliku zmienionym przez Claude'a (tylko z konfiguracją Prettiera, bez Markdowna) | usuń wpis `PostToolUse` z `.claude/settings.json` |
| Bez podpisu Claude | klucz `attribution` w `.claude/settings.json` | commity i PR bez `Co-Authored-By: Claude` i „Generated with Claude Code” | usuń klucz `attribution` |
| Bramka przed commitem | `.githooks/pre-commit` (włącza ją `git config core.hooksPath .githooks`, robi to każde `./zbuduj`) | zatrzymuje commit z sekretami, z niedodanymi plikami kodu albo gdy `./zbuduj sprawdz` nie przechodzi | `git config --unset core.hooksPath` |
| Narzędzia do budowania | `narzedzia/Containerfile`, skrypt `zbuduj`; obraz, SDK Androida i biblioteki w `~/.cache/budzet-narzedzia/` | Rust, dx, Java, SDK Androida w kontenerze Podmana zamiast w systemie; kontener bez sieci (poza komendami z „pobierz”), telemetria dx i narzędzi Google wyłączona; komendy z siecią wypisują raport połączeń (`logi/`) | `./zbuduj usun-narzedzia` |

Ogólne zasady, skille i automaty: `~/.claude/MOJA-KONFIGURACJA.md`.

## Zmiany

- 2026-11-29: podagenci na Opus 5.5 z `effort: medium` (wcześniej `high`) – linia w `CLAUDE.md`, część „Jak ze mną pracować”.
- 2026-11-29: w `CLAUDE.md` (część „O projekcie”) odnośnik do planu rozwoju `docs/plan-rozwoju.md`.
- 2026-11-29: w `CLAUDE.md` dwie pułapki: typ pliku przy zakładaniu w SAF, podagent w worktree bez `git stash`.
- 2026-11-29: w `CLAUDE.md` pułapka o `.gradle/` w gicie zastąpiona: `.gradle/`, `.kotlin/`, `.android/` poza gitem.
- 2026-11-29: w `CLAUDE.md` („Praca z kodem”) zasada: nic prywatnego na GitHuba, przeszukanie przed gałęzią `github`.
