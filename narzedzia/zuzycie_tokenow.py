#!/usr/bin/env python3
"""Zużycie tokenów w zapisach sesji Claude Code.

Użycie: python3 narzedzia/zuzycie_tokenow.py ~/.claude/projects/<folder-projektu> [kolejne foldery…]

Koszt w jednostkach względnych (cena wejścia = 1): odczyt z cache 0,1, zapis do cache 1,25 (5 min) albo 2 (1 h),
wyjście 5. To przybliżenie cennika, nie faktura.
"""
import collections
import glob
import json
import os
import sys


def koszt(u):
    cc = u.get("cache_creation") or {}
    zapis_1h = cc.get("ephemeral_1h_input_tokens", 0) or 0
    zapis_5m = cc.get("ephemeral_5m_input_tokens", 0) or 0
    if zapis_1h + zapis_5m == 0:
        zapis_5m = u.get("cache_creation_input_tokens", 0) or 0
    return ((u.get("input_tokens", 0) or 0) + 0.1 * (u.get("cache_read_input_tokens", 0) or 0)
            + 1.25 * zapis_5m + 2 * zapis_1h + 5 * (u.get("output_tokens", 0) or 0))


def kontekst(u):
    return sum(u.get(k, 0) or 0 for k in ("input_tokens", "cache_read_input_tokens", "cache_creation_input_tokens"))


def wywolania(sciezka):
    """Kolejne odpowiedzi modelu z pliku sesji; jedna odpowiedź zajmuje kilka linii o tym samym id."""
    widziane = set()
    for linia in open(sciezka, errors="ignore"):
        try:
            d = json.loads(linia)
        except ValueError:
            continue
        if d.get("type") != "assistant":
            continue
        m = d.get("message", {})
        if not m.get("usage") or m.get("id") in widziane:
            continue
        widziane.add(m.get("id"))
        yield d.get("timestamp", ""), m


def pierwsza_wiadomosc(sciezka):
    for linia in open(sciezka, errors="ignore"):
        try:
            d = json.loads(linia)
        except ValueError:
            continue
        c = d.get("message", {}).get("content") if d.get("type") == "user" else None
        if isinstance(c, str) and not c.startswith("<"):
            return c[:60].replace("\n", " ")
    return ""


def main(foldery):
    sesje = []
    przedzialy = collections.Counter()
    modele = collections.Counter()
    starty = []
    for folder in foldery:
        projekt = os.path.basename(folder.rstrip("/"))
        for plik in sorted(glob.glob(os.path.join(folder, "*.jsonl"))):
            s = dict(projekt=projekt, id=os.path.basename(plik)[:8], glowna=0.0, podagenci=0.0,
                     n_pod=0, kroki=0, ctx_max=0, start="", tekst=pierwsza_wiadomosc(plik))
            pliki = [(False, plik)] + [(True, p) for p in glob.glob(plik[:-6] + "/subagents/*.jsonl")]
            for podagent, p in pliki:
                s["n_pod"] += podagent
                pierwsze = True
                for ts, m in wywolania(p):
                    u = m["usage"]
                    k, ctx = koszt(u), kontekst(u)
                    if pierwsze and not podagent:
                        starty.append(ctx)
                    pierwsze = False
                    s["start"] = min(s["start"] or ts, ts)
                    s["podagenci" if podagent else "glowna"] += k
                    s["kroki"] += not podagent
                    s["ctx_max"] = max(s["ctx_max"], ctx)
                    modele[m.get("model", "?")] += k
                    przedzial = "<100k" if ctx < 1e5 else "100-150k" if ctx < 1.5e5 else "150-200k" if ctx < 2e5 else ">200k"
                    przedzialy[przedzial] += k
            sesje.append(s)

    razem = sum(s["glowna"] + s["podagenci"] for s in sesje) or 1
    print(f"Razem: {razem / 1e6:.1f} mln jednostek, {len(sesje)} sesji")
    print("data  projekt              sesja    udział  główna  podagenci(n)  kroki  ctx max  pierwsza wiadomość")
    for s in sorted(sesje, key=lambda s: s["start"]):
        r = s["glowna"] + s["podagenci"]
        print(f"{s['start'][5:10]} {s['projekt'][-20:]:20} {s['id']} {100 * r / razem:5.1f}% {s['glowna'] / 1e6:6.2f}"
              f" {s['podagenci'] / 1e6:6.2f}({s['n_pod']:2}) {s['kroki']:6} {s['ctx_max'] // 1000:6}k  {s['tekst']}")
    print("\nKoszt według długości kontekstu w chwili wywołania:")
    for p in ("<100k", "100-150k", "150-200k", ">200k"):
        print(f"  {p:9} {100 * przedzialy[p] / razem:4.0f}%")
    print("Podagenci:", f"{100 * sum(s['podagenci'] for s in sesje) / razem:.0f}%")
    print("Modele:", ", ".join(f"{k} {100 * v / razem:.0f}%" for k, v in modele.most_common()))
    if starty:
        print(f"Kontekst na starcie sesji: {min(starty) // 1000}–{max(starty) // 1000}k tokenów")


if __name__ == "__main__":
    main(sys.argv[1:] or sys.exit(__doc__))
