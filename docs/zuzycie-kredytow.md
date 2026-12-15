# Zużycie kredytów – wnioski z projektu budżetu (2026-12-15)

Brief dla agenta, który przejrzy sesje użytkownika także w innych projektach (centrala, inne aplikacje) i zaproponuje **jedno wspólne rozwiązanie**. Pochodzi z sesji budżetu, która mierzyła tylko ten projekt.

## Zadanie
1. Ten sam pomiar zrób na wszystkich projektach: `python3 narzedzia/zuzycie_tokenow.py ~/.claude/projects/<folder>…`. Pokazuje udział każdej sesji, podagentów i modeli, koszt według długości kontekstu i rozmiar kontekstu na starcie.
2. Sprawdź, czy przyczyny opisane niżej powtarzają się wszędzie, czy to cecha budżetu. Szukaj też nowych.
3. Zaproponuj jedno rozwiązanie dla wszystkich projektów: zmiany w zasadach ogólnych (`~/.claude/CLAUDE.md`), we wzorze projektów z centrali i w ustawieniach. Zmiany zasad i skilli idą jako propozycje do centrali (format w zasadach użytkownika).
4. Wynik ma być krótki, po polsku. Każdy punkt: co zmienić, szacowana oszczędność, koszt dla użytkownika. Rekomendacja na początku, a użytkownik odpowiada numerami.

## Pomiar budżetu (28.11–15.12, 30 sesji)
Jednostki są względne, cena wejścia = 1: odczyt z pamięci podręcznej (cache) 0,1, zapis do niej 1,25–2, wyjście 5. To przybliżenie cennika, nie faktura. Rzeczywistych kredytów nikt jeszcze nie sprawdzał.

| Przyczyna | Udział | Szczegóły |
|---|---|---|
| Długie sesje | ~40% | 40% kosztu to wywołania przy kontekście powyżej 200 tys. tokenów, a 15% przy 150–200 tys. Rekordy: 489 tys. (30.11, 219 kroków) oraz 265 kroków (28.11). Każdy krok wysyła całą historię, więc pod koniec sesji krok kosztuje 3–4 razy więcej niż na początku. |
| Stały start | ~25% | Na starcie sesji kontekst ma 68–80 tys. tokenów i rośnie z czasem: 28.11 było to 68 tys., 15.12 już 80 tys. Składają się na to opisy narzędzi (Claude Docs, artefakty, przeglądarka, widżety, wykresy, zarządzanie sesjami), lista skilli, zasady ogólne, `CLAUDE.md` projektu (26 tys. znaków) i `HANDOVER.md`. Sekcje „Jak ze mną pracować”, „Źródła i licencje” i „Praca z kodem” w projektowym `CLAUDE.md` niemal dosłownie powtarzają zasady ogólne, więc wczytują się dwa razy. |
| Podagenci | 23% | Każdy startuje od zera: płaci za te same ~80 tys. tokenów i czyta pliki od nowa. W sesji z 14.12 było 11 podagentów i zjedli 55% jej kosztu. Przyczyna to zasada „każdy niezależny problem → osobny podagent Opus”, stosowana także do drobnych poprawek. |
| Model | 99% Opus | Najdroższy model robi też rutynę: commity, „dalej”, poprawki tekstów, sprawdzanie na telefonie. |
| Obrazy i czytanie plików | kilka % | Do 72 zrzutów w jednej sesji. Wyniki `Read` dały łącznie ok. 28 MB. |

Wzorzec z historii: sesja zaczyna się od „Przeczytaj HANDOVER.md” albo „dalej”, a potem ciągnie kilka zadań z rzędu (plan → kilka commitów → przegląd → telefon), choć po każdym commicie powstaje świeży `HANDOVER.md`.

## Hipotezy do sprawdzenia w innych projektach
- Czy zasady ogólne i projektowe powielają się także gdzie indziej (wzór z centrali kopiuje zasady ogólne do projektu)?
- Czy stały start jest podobny wszędzie? Wtedy przyczyną są narzędzia i skille, a nie projekt.
- Czy podagenci zjadają dużo także tam, gdzie zasady o nich nie mówią?
- Ile sesji przekracza 150 tys. tokenów i czy mają w środku zakończone zadanie (commit, `HANDOVER.md`), po którym można było zacząć od nowa?

## Propozycje z sesji budżetu (do potwierdzenia na szerszych danych)
1. **Nowa sesja po zakończonym zadaniu.** Po commicie i `HANDOVER.md`, albo gdy kontekst przekroczy ok. 150 tys., agent mówi „zacznij nową sesję”. Rekomendowane, szacunkowo ok. 30% oszczędności.
2. **Mniej podagentów.** Tylko dla dużej, osobnej części pracy. Drobiazgi agent robi sam po kolei, proste zadania podagentów idą na Sonnecie. Oszczędność 10–15%, koszt: wolniej przy kilku dużych rzeczach naraz.
3. **Zasady bez powtórzeń.** Projektowy `CLAUDE.md` zawiera tylko różnice i sprawy projektu. Stare, jednorazowe pułapki przenieść do pliku czytanego na żądanie. Oszczędność: ok. 5–6 tys. tokenów na każdy krok.
4. **Tańszy model na rutynę.** Sonnet do „dalej”, drobnych poprawek i telefonu, Opus do planowania i trudnych błędów. Wymaga kliknięcia użytkownika, ewentualnie przypomnienia od agenta.
5. **Wyłączenie nieużywanych narzędzi w projekcie** (np. Claude Docs, widżety, wykresy). To ustawienie, więc propozycja do centrali, a wgrywa użytkownik.

## Ograniczenia
- Mierzony był tylko budżet. Nie wiadomo, jaką część całego zużycia stanowi.
- Udział poszczególnych narzędzi w stałym starcie jest oszacowany, nie zmierzony.
- Zapisy sesji leżą w `~/.claude/projects/<folder>/*.jsonl`, a podagenci w `<sesja>/subagents/*.jsonl`. W sandboxie jest do nich dostęp tylko do odczytu.
