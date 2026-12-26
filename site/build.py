"""Builds the website: python site/build.py, the result is in site/dist.

One page for every plugin, in the colours of the plugin, and a home page. Everything comes from the
code (plugins.json, see crates/suite/examples/site.rs), the comparisons in docs/checklists and the
texts in about.json, so the pages say what the plugins do.
"""
import html, json, pathlib, re, shutil

ROOT = pathlib.Path(__file__).resolve().parent.parent
SITE = ROOT / "site"
DIST = SITE / "dist"
HOME = "https://diellirexhaj.github.io/wright-instruments/"
REPO = "https://github.com/diellirexhaj/wright-instruments"
GET = REPO + "/releases/latest"
VERSION = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text("utf8"), re.M).group(1)
e = html.escape


def rgb(c): return [int(c[i:i + 2], 16) / 255 for i in (1, 3, 5)]
def tone(c): return sum(w * (v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4) for w, v in zip((0.2126, 0.7152, 0.0722), rgb(c)))
def contrast(a, b): a, b = sorted((tone(a), tone(b)), reverse=True); return (a + 0.05) / (b + 0.05)
def blend(a, b, k): return "#" + "".join(f"{round(255 * (x + (y - x) * k)):02x}" for x, y in zip(rgb(a), rgb(b)))


def readable(c, back, ink, least=4.6):
    """Moves a colour towards the ink until text in it can be read."""
    for k in range(21):
        out = blend(c, ink, k / 20)
        if contrast(out, back) >= least: return out
    return ink


def look(c):
    ink = c["ink"] if contrast(c["ink"], c["back"]) >= 7 else ("#ffffff" if tone(c["back"]) < 0.2 else "#111111")
    worst = c["panel"] if contrast(ink, c["panel"]) < contrast(ink, c["back"]) else c["back"]
    if contrast(ink, c["panel"]) < 5: c = {**c, "panel": blend(c["back"], ink, 0.07)}; worst = c["panel"]
    on = "#000000" if contrast("#000000", c["accent"]) > contrast("#ffffff", c["accent"]) else "#ffffff"
    return (f"--back:{c['back']};--panel:{c['panel']};--ink:{ink};--dim:{readable(c['dim'], worst, ink)};"
            f"--accent:{c['accent']};--mark:{readable(c['accent'], worst, ink)};--on:{on};--line:{blend(c['back'], ink, 0.18)}")


def inline(s):
    s = e(s, quote=False)
    s = re.sub(r"`([^`]+)`", r"<code>\1</code>", s)
    s = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", s)
    s = re.sub(r"\[([^\]]+)\]\((https?://[^)\s]+)\)", r'<a href="\2">\1</a>', s)
    return re.sub(r'(?<!["=>/\w])(https?://[^\s<,;)]+[^\s<,;).])', r'<a href="\1">\1</a>', s)


def markdown(text):
    """The part of Markdown that the checklists use."""
    out, lines, i = [], text.split("\n"), 0
    while i < len(lines):
        l = lines[i]
        if l.startswith("|"):
            rows = []
            while i < len(lines) and lines[i].startswith("|"):
                rows.append([c.strip() for c in re.split(r"(?<!\\)\|", lines[i].strip().strip("|"))]); i += 1
            head, body = rows[0], rows[2:]
            out.append('<div class="wide" tabindex="0" role="region" aria-label="Comparison"><table><thead><tr>' + "".join(f"<th>{inline(c)}</th>" for c in head) + "</tr></thead><tbody>"
                       + "".join("<tr>" + "".join(f"<td>{inline(c)}</td>" for c in r) + "</tr>" for r in body) + "</tbody></table></div>")
            continue
        if l.startswith("## "): out.append(f"<h3>{inline(l[3:])}</h3>")
        elif l.startswith("- "):
            items = []
            while i < len(lines) and lines[i].startswith(("- ", "  ")):
                if lines[i].startswith("- "): items.append(lines[i][2:])
                else: items[-1] += " " + lines[i].strip()
                i += 1
            out.append("<ul>" + "".join(f"<li>{inline(t)}</li>" for t in items) + "</ul>"); continue
        elif l.strip() and not l.startswith("# "):
            part = [l]
            while i + 1 < len(lines) and lines[i + 1].strip() and not lines[i + 1].startswith(("|", "#", "- ")): i += 1; part.append(lines[i])
            cls = ' class="small"' if part[0].startswith("Source") else ""
            out.append(f"<p{cls}>{inline(' '.join(part))}</p>")
        i += 1
    return "\n".join(out)


OPEN = '<svg class="open" viewBox="0 0 24 24" aria-hidden="true"><path d="M9.2 20.6a9.6 9.6 0 1 1 5.6 0L12.9 15a3.2 3.2 0 1 0-1.8 0z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/></svg>'


PERSON = {"@type": "Person", "@id": "https://diellirexhaj.pages.dev/#person", "name": "Dielli Rexhaj", "url": "https://diellirexhaj.pages.dev/",
          "sameAs": ["https://github.com/diellirexhaj", "https://www.linkedin.com/in/dielli-rexhaj-3352b7411"]}


def data(name, about, path, picture, version):
    """What search engines read: the plugin, that it is free, and who made it."""
    d = {"@context": "https://schema.org", "@type": "SoftwareApplication", "@id": f"{HOME}{path}#app", "name": name, "url": HOME + path, "description": about,
         "applicationCategory": "MultimediaApplication", "applicationSubCategory": "Music plugin", "operatingSystem": "Windows, macOS, Linux", "softwareVersion": version,
         "image": HOME + picture, "downloadUrl": GET, "sameAs": REPO, "license": REPO + "/blob/main/LICENSE", "isAccessibleForFree": True,
         "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"}, "author": PERSON}
    if path: d["isPartOf"] = {"@type": "WebSite", "name": "Wright Instruments", "url": HOME}
    return json.dumps(d, ensure_ascii=False).replace("</", "<\\/")


def page(title, about, path, style, body, picture, version=VERSION):
    up = "../" if path else "./"
    return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{e(title)}</title>
<meta name="description" content="{e(about)}">
<meta name="author" content="Dielli Rexhaj">
<meta property="og:title" content="{e(title)}">
<meta property="og:description" content="{e(about)}">
<meta property="og:type" content="website">
<meta property="og:url" content="{HOME}{path}">
<meta property="og:image" content="{HOME}{picture}">
<meta name="twitter:card" content="summary_large_image">
<link rel="canonical" href="{HOME}{path}">
<link rel="icon" href="{up}icon.svg" type="image/svg+xml">
<link rel="author" href="https://diellirexhaj.pages.dev/">
<link rel="stylesheet" href="{up}style.css">
<script type="application/ld+json">{data(title.split(":")[0], about, path, picture, version)}</script>
</head>
<body style="{style}">
<a class="skip" href="#main">Skip to the content</a>
<header class="bar"><a class="brand" href="{up}">Wright Instruments</a><nav aria-label="Main"><a href="{up}#plugins">All plugins</a><a class="source" href="{REPO}">{OPEN}Open source</a><a class="button small-button" href="{GET}">Download</a></nav></header>
<main id="main">
{body}
</main>
<footer><p>{OPEN} Free and open source under the MIT licence. Created by <a href="https://diellirexhaj.pages.dev/">Dielli Rexhaj</a>.</p><p><a href="{REPO}">Source code</a> <a href="{REPO}/issues">Report a problem</a> <a href="{GET}">Download</a></p></footer>
</body>
</html>
"""


def card(p, up):
    return (f'<a class="card" href="{up}{p["id"]}/" style="{look(p["colors"])}" data-find="{e(" ".join((p["name"], p["tagline"], p.get("words", ""))).lower())}">'
            f'<img src="{up}pictures/{p["id"]}-small.webp" alt="" loading="lazy" width="560" height="360"><span class="name">{e(p["name"])}</span><span class="tag">{e(p["tagline"])}</span></a>')


PACK = f"""<section class="pack"><h2>One pack, all 52</h2>
<p>There is one free download. It holds this plugin, the other 55 and the app, for Windows, macOS and Linux.</p>
<p class="actions"><a class="button" href="{GET}">Download the pack</a></p>
<p class="small">On a Mac, open Wright-Instruments-Mac.pkg, which installs everything. The pack holds version {VERSION} of the 55 Wright plugins and Ampwright 0.3.0. They are tested by measurement and by an independent plugin tester, but not yet in a real music program or with a real keyboard.</p></section>"""


def plugin(p, near, about):
    sounds = sum(len(b["names"]) for b in p["sounds"])
    controls = sum(len(c["all"]) for c in p["controls"])
    a = about.get(p["id"], {})
    text = "".join(f"<p>{e(t)}</p>" for t in a.get("text", []))
    points = "".join(f"<li><strong>{e(h)}</strong> {e(t)}</li>" for h, t in a.get("points", []))
    checklist = (ROOT / "docs/checklists" / f'{p["id"]}.md').read_text("utf8")
    against = re.search(r"^# \S+ against (.+)$", checklist, re.M)
    banks = "".join(f'<section><h3>{e(b["bank"])} <span>{len(b["names"])}</span></h3><p>{e(", ".join(b["names"]))}</p></section>' for b in p["sounds"])
    pages = "".join(f'<section><h3>{e(c["page"] or "Main")} <span>{len(c["all"])}</span></h3><p>' + ", ".join(
        e(d["name"]) + (f' <small>({len(d["choices"])} choices)</small>' if len(d["choices"]) > 2 else "") for d in c["all"]) + "</p></section>" for c in p["controls"])
    body = f"""<section class="hero"><h1>{e(p["name"])}</h1><p class="version">Version {VERSION}</p><p class="lead">{e(p["tagline"])}</p>
<p class="actions"><a class="button" href="{GET}">Download free</a><a class="plain" href="#sounds">See all {sounds} sounds</a></p>
<img class="shot" src="../pictures/{p["id"]}.webp" alt="The window of {e(p["name"])}" width="1040" height="662"></section>
<ul class="facts"><li><b>{sounds}</b> ready sounds</li><li><b>{controls}</b> controls of its own</li><li><b>{"Instrument" if p["instrument"] else "Effect"}</b> VST3, CLAP and app</li><li><b>Free</b> nothing locked</li></ul>
{f'<section class="text"><h2>What it does</h2>{text}<ul class="points">{points}</ul></section>' if text or points else ""}
<section id="sounds"><h2>All {sounds} sounds</h2><div class="lists">{banks}</div></section>
<section><h2>All controls</h2><div class="lists">{pages}</div></section>
<section class="compare"><h2>Next to {inline(against.group(1)) if against else "the paid ones"}</h2>{markdown(checklist)}</section>
{PACK}
<section><h2>More like this</h2><div class="cards">{"".join(card(q, "../") for q in near)}</div></section>"""
    return page(f'{p["name"]}: free VST3 and CLAP plugin', f'{p["tagline"]}. Free, open source, {sounds} ready sounds, for Windows, macOS and Linux. Created by Dielli Rexhaj.', p["id"] + "/", look(p["colors"]), body, f'pictures/{p["id"]}.webp')


def ampwright(near, about, colors):
    a = about["ampwright"]
    body = f"""<section class="hero"><h1>Ampwright</h1><p class="version">Version 0.3.0</p><p class="lead">{e(a["tagline"])}</p>
<p class="actions"><a class="button" href="{GET}">Download free</a><a class="plain" href="https://diellirexhaj.github.io/ampwright/">Play it in the browser</a></p>
<img class="shot" src="../pictures/ampwright.webp" alt="Bohemian Rhapsody in Ampwright: a wooden amp with a blue cabinet between pedals" width="1040" height="662"></section>
<ul class="facts">{"".join(f"<li><b>{e(h)}</b> {e(t)}</li>" for h, t in a["facts"])}</ul>
<section class="text"><h2>What it does</h2>{"".join(f"<p>{e(t)}</p>" for t in a["text"])}<ul class="points">{"".join(f"<li><strong>{e(h)}</strong> {e(t)}</li>" for h, t in a["points"])}</ul></section>
{PACK}
<section><h2>More like this</h2><div class="cards">{"".join(card(q, "../") for q in near)}</div></section>"""
    return page("Ampwright: free guitar amp sim and plugin", a["tagline"] + " Free and open source, created by Dielli Rexhaj.", "ampwright/", look(colors), body, "pictures/ampwright.webp", "0.3.0")


def main():
    plugins = json.loads((SITE / "plugins.json").read_text("utf8"))
    about = json.loads((SITE / "about.json").read_text("utf8"))
    groups = re.findall(r'Group \{\s*name: "([^"]+)",\s*about: "([^"]+)",\s*all: wright_(\w+)::ALL', (ROOT / "crates/app/src/catalog.rs").read_text("utf8"))
    assert {g[2] for g in groups} == {p["group"] for p in plugins}, "a group is missing"
    for p in plugins: p["words"] = about[p["id"]]["words"]
    dark = {"back": "#0b0b0d", "panel": "#17171a", "ink": "#f4f4f5", "dim": "#a3a3ab", "accent": "#f4f4f5", "line": "#2a2a30"}
    amp = {"id": "ampwright", "name": "Ampwright", "tagline": about["ampwright"]["tagline"], "words": about["ampwright"]["words"], "colors": {**dark, "back": "#101014", "accent": "#e0a03c"}}
    if DIST.exists(): shutil.rmtree(DIST)
    shutil.copytree(SITE / "pictures", DIST / "pictures")
    shutil.copytree(ROOT / "crates/core/assets/fonts", DIST / "fonts")
    for f in ("style.css", "icon.svg", "find.js"): shutil.copy(SITE / f, DIST / f)
    for p in plugins:
        near = [q for q in plugins if q["group"] == p["group"] and q is not p][:4]
        (DIST / p["id"]).mkdir()
        (DIST / p["id"] / "index.html").write_text(plugin(p, near, about), "utf8")
    (DIST / "ampwright").mkdir()
    (DIST / "ampwright" / "index.html").write_text(ampwright([p for p in plugins if p["group"] in ("rhythm", "plucked")][:4], about, amp["colors"]), "utf8")
    total = sum(len(b["names"]) for p in plugins for b in p["sounds"])
    shelves = f'<section class="group"><h3>Guitar amp</h3><p>The amps, pedals and cabinets of 487 songs</p><div class="cards">{card(amp, "./")}</div></section>'
    shelves += "".join(f'<section class="group"><h3>{e(n)}</h3><p>{e(t)}</p><div class="cards">{"".join(card(p, "./") for p in plugins if p["group"] == c)}</div></section>' for n, t, c in groups)
    body = f"""<section class="hero home"><h1>52 plugins for making music. One free pack.</h1>
<p class="lead">Pianos, organs, synths, strings, guitars, drums, and the effects to mix them. With an app for playing right away. Created by <a href="https://diellirexhaj.pages.dev/">Dielli Rexhaj</a>.</p>
<p class="actions"><a class="button" href="{GET}">Download the pack</a><a class="plain" href="#plugins">See every plugin</a></p>
<div class="trio" aria-hidden="true"><img src="pictures/wavewright.webp" alt=""><img src="pictures/tinewright.webp" alt=""><img src="pictures/hammerwright.webp" alt=""></div></section>
<ul class="facts"><li><b>{total:,}</b> ready sounds</li><li><b>487</b> songs in the guitar amp</li><li><b>VST3, CLAP, app</b> Windows, macOS, Linux</li><li><b>Free</b> nothing locked</li></ul>
<section id="plugins"><div class="find"><h2>Every plugin has its own page</h2><label>Search <input id="find" type="search" placeholder="piano, reverb, bass" autocomplete="off"></label></div><p id="none" hidden>No plugin fits. Try another word.</p>{shelves}</section>
{PACK.replace("It holds this plugin, the other 55 and the app", "It holds all 56 plugins and the app")}
<script src="find.js" defer></script>"""
    (DIST / "index.html").write_text(page("Wright Instruments: 52 free music plugins in one pack", "Free, open-source instruments and effects as VST3, CLAP and app: pianos, organs, synths, strings, guitars, drums, mixing and vocals. Created by Dielli Rexhaj.", "", look(dark), body, "pictures/hammerwright.webp"), "utf8")
    urls = [""] + [p["id"] + "/" for p in plugins] + ["ampwright/"]
    (DIST / "sitemap.xml").write_text('<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">' + "".join(f"<url><loc>{HOME}{u}</loc></url>" for u in urls) + "</urlset>\n", "utf8")
    print(len(urls), "pages")


main()
