"""Comprobador 1:1 entre tests y figuras SVG (regla «un diagrama por test»).

Cruza tres fuentes:
  * los `#[test] fn nombre` reales en `src/*.rs` (fuente de verdad de los tests),
  * las tablas de las baterías en `doc/tests/bateria-tests-*.md`: cada fila
    empieza por `` | `nombre_del_test` | `` y debe citar su figura
    `bateria-tests/<figura>.svg`,
  * los `.svg` que existen en `doc/tests/bateria-tests/`.

Reporta: tests sin fila en la batería, filas sin test real, filas sin figura,
figuras inexistentes, figuras huérfanas y figuras duplicadas.

Uso: python doc/tests/verificar-1a1.py   (desde la raíz del repo)
Salida: 0 si todo cuadra, 1 si hay cualquier descuadre.
"""

import glob
import os
import re
import sys

# nombre del md de batería -> módulo Rust que documenta
BATERIAS = {
    "doc/tests/bateria-tests-hex-grid.md": "hex_grid",
    "doc/tests/bateria-tests-game-systems.md": "game_systems",
    "doc/tests/bateria-tests-combat-system.md": "combat_system",
    "doc/tests/bateria-tests-render-system.md": "render_system",
    "doc/tests/bateria-tests-main.md": "main",
    "doc/tests/bateria-tests-environment-system.md": "environment_system",
    "doc/tests/bateria-tests-save-system.md": "save_system",
    "doc/tests/bateria-tests-shop-system.md": "shop_system",
    "doc/tests/bateria-tests-ui-system.md": "ui_system",
    "doc/tests/bateria-tests-pathfinding-system.md": "pathfinding_system",
    "doc/tests/bateria-tests-map-generator.md": "map_generator",
    "doc/tests/bateria-tests-ai-system.md": "ai_system",
    "doc/tests/bateria-tests-camera-system.md": "camera_system",
    "doc/tests/bateria-tests-vfx-system.md": "vfx_system",
    "doc/tests/bateria-tests-battle-end-system.md": "battle_end_system",
    "doc/tests/bateria-tests-skill-system.md": "skill_system",
}
CARPETA_FIGURAS = "doc/tests/bateria-tests"

# Figuras exentas de la regla 1:1: ilustran un bloque/andamiaje (o varios tests a
# la vez), no un test concreto, por eso no ocupan la columna «Figura» de la tabla.
EXENTAS = {
    "combate-andamiaje.svg",        # la cadena de sistemas + gatillo + espía
    "combate-escenario-dorado.svg", # escala común de los tests de ventaja de rasgo
    "combate-suelo-y-cuesta.svg",   # bordes del bloque 3 (cuesta arriba / daño mínimo)
    "distancia-por-maximo.svg",     # ilustración genérica del max(dq,dr,ds)
    "pixel-proyeccion-origen-vecinos.svg",  # círculo √3·R de los 6 vecinos proyectados
    "pathfinding-leyenda-terrenos.svg",     # terrenos, costes y marcadores de la batería
    "skill-andamiaje.svg",                 # puertas + ramas + piezas del andamiaje (plan 098)
}

FILA_TEST = re.compile(r"^\|\s*`(\w+)`\s*\|(.*)$", re.M)
CITA_SVG = re.compile(r"bateria-tests/([\w.-]+\.svg)")


def tests_reales(modulo):
    """Nombres de `#[test] fn ...` en `src/<modulo>.rs`."""
    ruta = os.path.join("src", modulo + ".rs")
    txt = open(ruta, encoding="utf-8").read()
    return [m for m in re.finditer(r"#\[test\]\s*(?:///[^\n]*\n\s*)*fn (\w+)\(", txt)]


def main():
    problemas = []
    # Los *_old.svg son copias de comparación visual (plan 035): nadie las cita en
    # una batería, así que no cuentan como figuras ni como huérfanas.
    figuras_reales = {
        os.path.basename(p) for p in glob.glob(os.path.join(CARPETA_FIGURAS, "*.svg"))
        if not os.path.basename(p).endswith("_old.svg")
    }
    citas_totales = []
    for md, modulo in BATERIAS.items():
        if not os.path.exists(md):
            problemas.append("FALTA LA BATERIA: %s" % md)
            continue
        txt = open(md, encoding="utf-8").read()
        reales = {m.group(1) for m in tests_reales(modulo)}
        filas = {m.group(1): m.group(2) for m in FILA_TEST.finditer(txt)}
        nombradas = list(filas)
        duplicadas = sorted({n for n in nombradas if nombradas.count(n) > 1})
        if duplicadas:
            problemas.append("%s: filas duplicadas %s" % (md, duplicadas))
        sin_fila = sorted(reales - set(filas))
        fila_huerfana = sorted(set(filas) - reales)
        if sin_fila:
            problemas.append("%s: tests sin fila en la bateria: %s" % (md, sin_fila))
        if fila_huerfana:
            problemas.append("%s: filas sin test real (renombrado/borrado?): %s" % (md, fila_huerfana))
        for nombre, resto in filas.items():
            figuras = CITA_SVG.findall(resto)
            if not figuras:
                problemas.append("%s: el test `%s` no cita figura" % (md, nombre))
            for f in figuras:
                citas_totales.append(f)
                if f not in figuras_reales:
                    problemas.append("%s: figura inexistente bateria-tests/%s (test `%s`)" % (md, f, nombre))
        print("%-45s tests=%-3d filas=%-3d" % (modulo, len(reales), len(filas)))
    huerfanas = sorted(figuras_reales - set(citas_totales) - EXENTAS)
    if huerfanas:
        problemas.append("figuras huérfanas (ninguna bateria las cita): %s" % huerfanas)
    repetidas = sorted({f for f in citas_totales if citas_totales.count(f) > 1})
    if repetidas:
        problemas.append("figuras citadas por varios tests: %s" % repetidas)
    print("figuras en %s: %d | citas: %d" % (CARPETA_FIGURAS, len(figuras_reales), len(citas_totales)))
    if problemas:
        print("\nDESCUADRE 1:1 (%d):" % len(problemas))
        for p in problemas:
            print("  -", p)
        return 1
    print("\n1:1 EN VERDE: cada test tiene su figura y cada figura su test.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
