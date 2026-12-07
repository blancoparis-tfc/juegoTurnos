"""Medidor de anchos de texto en los SVG del repo.

Estima el ancho de cada <text> (tabla de avances aproximada, sans-serif) y avisa de
desbordes de página/caja y solapes entre columnas.

Uso:
  python doc/tests/medir-svg.py                     # baterías de tests (por defecto)
  python doc/tests/medir-svg.py a.svg b.svg         # ficheros concretos
  python doc/tests/medir-svg.py doc/arquitectura    # un directorio completo (recursivo)
  python doc/tests/medir-svg.py --todo              # todos los SVG de doc/
"""

import glob
import os
import re
import sys
import xml.etree.ElementTree as ET

NARROW = set("iljtfrI.,:;'!|()[]{ }-/")
WIDE = set("mwMW@%")


def avance(ch):
    if ch == " ":
        return 0.30
    if ch in NARROW:
        return 0.40
    if ch in WIDE:
        return 0.88
    if ch.isdigit():
        return 0.64
    if ch.isupper():
        return 0.68
    if ord(ch) > 0x2000:  # flechas, raya, glifos simbólicos
        return 0.95
    return 0.57


def ancho(txt, fs):
    return sum(avance(c) for c in txt) * fs


def num(el, attr, fallo=None):
    v = el.get(attr)
    return float(v) if v is not None else fallo


def acumula_transform(el, dx=0.0, dy=0.0):
    """Devuelve (elemento, dx, dy) acumulando los translate() de los <g>."""
    r = []
    t = el.get("transform") if el.tag.split("}")[-1] == "g" else None
    if t:
        m = re.search(r"translate\(\s*(-?[\d.]+)[\s,]*(-?[\d.]+)?\s*\)", t)
        if m:
            dx += float(m.group(1))
            dy += float(m.group(2) or 0)
    r.append((el, dx, dy))
    for hijo in el:
        r.extend(acumula_transform(hijo, dx, dy))
    return r


def revisar(ruta):
    raiz = ET.parse(ruta).getroot()
    viewBox = raiz.get("viewBox")
    if not viewBox:
        return ["  FALTA viewBox"]
    _, _, pg_w, pg_h = (float(x) for x in viewBox.split())
    cajas = []
    for r, gdx, gdy in acumula_transform(raiz):
        if r.tag.endswith("rect"):
            x, y = num(r, "x", 0), num(r, "y", 0)
            w, h = num(r, "width"), num(r, "height")
            if w and h and w > 40 and h > 20 and w * h < 0.85 * pg_w * pg_h:
                x, y = x + gdx, y + gdy
                cajas.append((x, y, x + w, y + h))  # ignora el marco de fondo
    problemas = []
    previos = []
    for t, gdx, gdy in acumula_transform(raiz):
        if not t.tag.endswith("text") or not (t.text or "").strip():
            continue
        x, y = num(t, "x"), num(t, "y")
        if x is None or y is None:
            continue
        x += gdx
        y += gdy
        fs = num(t, "font-size", 12.0)
        w_txt = ancho(t.text, fs)
        ancla = t.get("text-anchor", "start")
        if ancla == "middle":
            x, fin = x - w_txt / 2, x + w_txt / 2
        elif ancla == "end":
            x, fin = x - w_txt, x
        else:
            fin = x + w_txt
        if x < 6:
            problemas.append("  SALE POR LA IZQUIERDA (x=%.0f): %r" % (x, t.text))
        if fin > pg_w - 6:
            problemas.append("  DESBORDE PÁGINA (fin=%.0f / %.0f): %r" % (fin, pg_w, t.text))
        for cx0, cy0, cx1, cy1 in cajas:
            if cx0 <= x < cx1 and cy0 < y < cy1 - 1:
                if fin > cx1 - 8:
                    problemas.append("  DESBORDE CAJA (%.0f..%.0f, fin=%.0f): %r" % (cx0, cx1, fin, t.text))
                break
            if cx0 > x and fin > cx0 and cy0 < y < cy1:
                problemas.append("  SOLAPE CAJA (x>=%.0f, fin=%.0f): %r" % (cx0, fin, t.text))
        for otro, ox, ofin, oy in previos:
            if abs(oy - y) < 6 and ox < fin - 4 and x < ofin - 4:
                problemas.append("  SOLAPE TEXTOS (y=%.0f): %r  <->  %r" % (y, otro, t.text))
        etiqueta = (t.text, x, fin, y)
        previos.append(etiqueta)
    return problemas


def expandir(patron):
    """Acepta ficheros, globs y directorios (estos últimos recursivos).

    Los `*_old.svg` (archivo de la versión anterior de una figura mejorada,
    ver plan 035) se ignoran: guardan los defectos a propósito y no deben avisar.
    """
    def vivo(p):
        return not p.endswith("_old.svg")

    if os.path.isdir(patron):
        return sorted(c for c in glob.glob(
            os.path.join(patron, "**", "*.svg"), recursive=True) if vivo(c))
    return sorted(c for c in glob.glob(patron) if vivo(c))


def main():
    argumentos = sys.argv[1:]
    if argumentos == ["--todo"]:
        patrones = ["doc"]
    elif not argumentos:
        patrones = ["doc/tests/bateria-tests/*.svg"]
    else:
        patrones = argumentos
    caminos = sorted(c for p in patrones for c in expandir(p))
    if not caminos:
        print("NINGUN SVG ENCONTRADO para:", patrones)
        return 1
    malo = False
    for ruta in caminos:
        try:
            problemas = revisar(ruta)
        except ET.ParseError as e:
            print("== %s : XML MAL FORMADO (%s)" % (ruta, e))
            malo = True
            continue
        if problemas:
            malo = True
            print("== %s" % ruta)
            print("\n".join(problemas))
        else:
            print("== %s : OK" % ruta)
    return 1 if malo else 0


if __name__ == "__main__":
    sys.exit(main())
