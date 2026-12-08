"""Build statementkit logo + badge SVGs from the docs' self-hosted fonts."""
import base64, re, os, shutil
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools.pens.svgPathPen import SVGPathPen

S = "/home/heshiming/.hermes/cache/scratch"
OUT = "/home/heshiming/assayer/statementkit/assets"
os.makedirs(OUT, exist_ok=True)

css = open("/home/heshiming/assayer/statementkit/docs/fonts.css").read()
faces = re.findall(r"@font-face\s*{([^}]*)}", css)
def face_font(i, weight, tag):
    b64 = re.search(r'base64,([A-Za-z0-9+/=]+)', faces[i]).group(1)
    p = f"{S}/f{i}.woff2"
    open(p, "wb").write(base64.b64decode(b64))
    f = TTFont(p)
    if "fvar" in f:
        f = instantiateVariableFont(f, {"wght": weight}, updateFontNames=True)
    out = f"{S}/{tag}.ttf"; f.save(out)
    return TTFont(out)

brand = TTFont(os.path.join(os.path.dirname(os.path.abspath(__file__)),
                            "fonts/hanken-grotesk-700-latin.woff2"))
mono = face_font(2, 500, "mono500")

def text_paths(font, text, size, tracking=0.0, kern=None):
    """Return (paths, width). paths = list of (d, x) in px, baseline y=0, y-down baked by caller."""
    cmap = font.getBestCmap()
    gs = font.getGlyphSet()
    upm = font["head"].unitsPerEm
    hmtx = font["hmtx"]
    sc = size / upm
    x = 0.0
    out = []
    for i, ch in enumerate(text):
        g = cmap[ord(ch)]
        pen = SVGPathPen(gs)
        gs[g].draw(pen)
        d = pen.getCommands()
        if d:
            out.append((d, round(x, 2), round(sc, 6)))
        x += hmtx[g][0] * sc + tracking
        if kern and i + 1 < len(text):
            x += kern.get(text[i:i+2], 0.0) * size
    return out, round(x - tracking, 2)

def r2(v): return round(v, 2)

INK = "#101012"; INK_D = "#e8eaed"; MUT = "#6b7280"; MUT_D = "#9aa0a8"
BLUE = "#1574c1"; HAIR = "#e8e8e5"; HAIR_D = "#2a2c30"; BG_D = "#101214"

# ---------- mark: blue tile with "sk" typeset from the brand font ----------
def sk_group(size):
    """white 'sk' centered in a tile of `size` px"""
    f = 0.60 * size
    paths, w = text_paths(brand, "sk", f, -0.02 * f)
    os2 = brand["OS/2"]
    capu = getattr(os2, "sCapHeight", 0) or brand["head"].ascender
    cap = capu / brand["head"].unitsPerEm * f
    x = (size - w) / 2
    y = size / 2 + cap / 2
    g = f'<g fill="#fff" transform="translate({r2(x)} {r2(y)})">'
    return g + "".join(f'<path d="{d}" transform="translate({px} 0) scale({s} {-s})"/>'
                       for d, px, s in paths) + "</g>"

def mark_svg(size, letter="sk", f_ratio=0.60):
    if letter != "sk":
        paths, w = text_paths(brand, letter, f_ratio * size, 0)
        os2 = brand["OS/2"]
        xu = getattr(os2, "sxHeight", 0) or brand["head"].ascender
        xh = xu / brand["head"].unitsPerEm * f_ratio * size
        g = (f'<g fill="#fff" transform="translate({r2((size-w)/2)} {r2(size/2+xh/2)})">'
             + "".join(f'<path d="{d}" transform="translate({px} 0) scale({s} {-s})"/>'
                       for d, px, s in paths) + "</g>")
    else:
        g = sk_group(size)
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 {size} {size}">
  <rect width="{size}" height="{size}" rx="{r2(size*0.23)}" fill="{BLUE}"/>
  {g}
</svg>'''

# ---------- lockup: tile + wordmark ----------
def logo():
    tile, gap = 44, 14
    xh = (getattr(brand["OS/2"], "sxHeight", 0) or brand["head"].ascender) / brand["head"].unitsPerEm
    fsize = r2(15.81 / xh)   # wordmark x-height canon: 15.8px on the 44px tile
    tracking = -0.01 * fsize
    kern = {"nt": -0.012, "tk": -0.004}   # open t/k pairs in Hanken; tk kept wider to free the shared t
    paths, tw = text_paths(brand, "statementkit", fsize, tracking, kern)
    os2 = brand["OS/2"]
    capu = getattr(os2, "sCapHeight", 0) or brand["head"].ascender
    cap = capu / brand["head"].unitsPerEm * fsize
    base = r2(tile / 2 + cap / 2 - 1.5)   # optical raise: all-lowercase mass
    W = r2(tile + gap + tw)
    p = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{tile}" viewBox="0 0 {W} {tile}">
  <style>.ink{{fill:{INK}}}@media(prefers-color-scheme:dark){{.ink{{fill:{INK_D}}}}}</style>
  <rect width="44" height="44" rx="10" fill="{BLUE}"/>
  {sk_group(44)}
  <g class="ink" transform="translate({tile + gap} {base})">{"".join(f'<path d="{d}" transform="translate({x} 0) scale({s} {-s})"/>' for d, x, s in paths)}</g>
</svg>'''
    open(f"{OUT}/logo.svg", "w").write(p)
    print("logo", W, cap)

# ---------- badges ----------
def badge(label, value, href=None, fname=None):
    h, fsize = 22, 11.5
    lp, lw = text_paths(mono, label, fsize, 0)
    vp, vw = text_paths(mono, value, fsize, 0)
    pad, gapx, sepx = 10, 9, 18
    x = pad
    lx = r2(x); x += lw + sepx
    sep = r2(lx + lw + sepx / 2 - 0.5)
    vx = r2(sep + 0.5 + gapx)
    W = r2(vx + vw + pad)
    ymid = h / 2
    lbase = r2(ymid + fsize * 0.36)
    a = f'<a xlink:href="{href}" href="{href}">' if href else ""
    b = "</a>" if href else ""
    p = f'''<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{W}" height="{h}" viewBox="0 0 {W} {h}">
  <style>
    .bg{{fill:#fff;stroke:{HAIR}}} .lb{{fill:{MUT}}} .vb{{fill:{INK}}} .hr{{stroke:{HAIR}}}
    @media(prefers-color-scheme:dark){{
      .bg{{fill:{BG_D};stroke:{HAIR_D}}} .lb{{fill:{MUT_D}}} .vb{{fill:{INK_D}}} .hr{{stroke:{HAIR_D}}}}}
    a:hover .bg{{stroke:{BLUE}}}
  </style>
  {a}<rect class="bg" x=".5" y=".5" width="{r2(W-1)}" height="{r2(h-1)}" rx="5.5"/>
  <g class="lb" transform="translate({lx} {lbase})">{"".join(f'<path d="{d}" transform="translate({x} 0) scale({s} {-s})"/>' for d, x, s in lp)}</g>
  <line class="hr" x1="{sep}" y1="4.5" x2="{sep}" y2="{r2(h-4.5)}"/>
  <g class="vb" transform="translate({vx} {lbase})">{"".join(f'<path d="{d}" transform="translate({x} 0) scale({s} {-s})"/>' for d, x, s in vp)}</g>{b}
</svg>'''
    open(f"{OUT}/{fname}", "w").write(p)
    print(fname, W)

open(f"{OUT}/mark.svg", "w").write(mark_svg(64))
open(f"{OUT}/mark-16.svg", "w").write(mark_svg(16, letter="s", f_ratio=0.72))

# Docs chrome consumes the same tiles; mdBook copies src/ into the book root.
DOCS = "/home/heshiming/assayer/statementkit/docs/src"
for f in ("mark.svg", "mark-16.svg"):
    shutil.copyfile(f"{OUT}/{f}", f"{DOCS}/{f}")
logo()
badge("license", "Apache-2.0", "LICENSE", "badge-license.svg")
badge("docs", "website", "https://heshiming.github.io/statementkit/", "badge-docs.svg")
badge("release", "0.5.0", "https://github.com/heshiming/statementkit/releases", "badge-release.svg")
