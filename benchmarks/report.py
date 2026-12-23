#!/usr/bin/env python3
"""Puts the results of run.sh into README.md and chart.svg."""
import json, pathlib, statistics as st

here = pathlib.Path(__file__).parent
WHAT = [
    ("one", "One label of 400 changes"),
    ("all", "All 400 labels change"),
    ("resize", "The window gets another width"),
    ("scroll", "A list of 1000 rows scrolls"),
    ("first", "The first picture"),
]
runs = {}
versions = {}
for line in (here / "results/raw.jsonl").read_text().splitlines():
    r = json.loads(line)
    versions[r["name"]] = r["version"]
    runs.setdefault((r["what"], r["name"]), []).append(r)
names = sorted(versions)
value = {k: {f: st.median(r[f] for r in rs) for f in ("cpu", "cpu95", "total", "total95")} for k, rs in runs.items()}
shown = lambda v: f"{v:.0f}" if v >= 20 else f"{v:.1f}" if v >= 10 else f"{v:.2f}"

out = []
for part, title in (("cpu", "CPU time per frame"), ("total", "Until the GPU has finished")):
    out += [f"### {title}", "", "Milliseconds, less is better. The best of each line is bold.", ""]
    out += ["| | " + " | ".join(f"{n} {versions[n]}" for n in names) + " |", "|---|" + "---:|" * len(names)]
    for what, words in WHAT:
        best = min(value[what, n][part] for n in names)
        cells = [shown(value[what, n][part]) for n in names]
        cells = [f"**{c}**" if value[what, n][part] == best else c for n, c in zip(names, cells)]
        out.append(f"| {words} | " + " | ".join(cells) + " |")
    out.append("")
rounds = len(runs["one", names[0]])
out.append(f"{rounds} rounds of 600 frames each; the numbers are the median round's median frame. "
           f"Measured on {(here / 'results/machine.txt').read_text().strip()}.")
readme = here / "README.md"
text = readme.read_text()
before, rest = text.split("<!-- results -->\n", 1)
after = rest.split("<!-- end of results -->", 1)[1]
readme.write_text(before + "<!-- results -->\n" + "\n".join(out) + "\n<!-- end of results -->" + after)

# One panel for each question: a bar is the whole frame, its first part is the CPU's share.
W, LEFT, BAR, STEP, HEAD = 760, 84, 14, 22, 34
panels = WHAT[:4]
height = 56 + len(panels) * (HEAD + STEP * len(names) + 14)
svg = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {height}" font-family="system-ui, sans-serif" font-size="12">',
       "<style>.ink{fill:#191919}.soft{fill:#666}.back{fill:#fff}.cpu{fill:#257de0}.gpu{fill:#f47230}"
       "@media (prefers-color-scheme:dark){.ink{fill:#efefef}.soft{fill:#9c9c9c}.back{fill:#191919}.cpu{fill:#338ced}.gpu{fill:#e76624}}</style>",
       f'<rect class="back" width="{W}" height="{height}" rx="8"/>',
       '<rect class="cpu" x="16" y="16" width="10" height="10" rx="2"/><text class="soft" x="32" y="25">CPU</text>',
       '<rect class="gpu" x="76" y="16" width="10" height="10" rx="2"/><text class="soft" x="92" y="25">then until the GPU has finished, in ms (each panel has its own scale)</text>']
y = 44
for what, words in panels:
    most = max(value[what, n]["total"] for n in names)
    svg.append(f'<text class="ink" x="16" y="{y + 18}" font-weight="600" font-size="13">{words}</text>')
    y += HEAD
    for n in sorted(names, key=lambda n: value[what, n]["total"]):
        v = value[what, n]
        k = (W - LEFT - 80) / most
        cpu, total = max(v["cpu"] * k, 2), v["total"] * k
        weight = ' font-weight="600"' if n == "earkeep" else ""
        svg.append(f'<text class="ink" x="{LEFT - 8}" y="{y + 11}" text-anchor="end"{weight}>{n}</text>'
                   f'<rect class="cpu" x="{LEFT}" y="{y}" width="{cpu:.1f}" height="{BAR}"/>'
                   f'<path class="gpu" d="M{LEFT + cpu + 2:.1f} {y}H{LEFT + total - 3:.1f}q3 0 3 3v{BAR - 6}q0 3-3 3H{LEFT + cpu + 2:.1f}z"/>'
                   f'<text class="soft" x="{LEFT + total + 6:.1f}" y="{y + 11}">{shown(v["total"])}</text>')
        y += STEP
    y += 14
svg.append("</svg>")
(here / "chart.svg").write_text("\n".join(svg) + "\n")
print("\n".join(out))
