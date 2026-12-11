# 📐 TDD — Diseño técnico de Hex Tactics (lo implementado)

Documento de Diseño Técnico (**TDD**, *Technical Design Document*): una **fotografía
del código** (`src/`) de lo que ya está implementado y montado en el `App`, con sus
figuras explicativas. No es el contrato de diseño (eso es el [GDD](../gdd/readme.md))
ni el inventario máquina-a-máquina del ECS (eso es [`doc/arquitectura/`](../arquitectura/readme.md)):
es la capa intermedia que explica **cómo está construido hoy** el juego.

> **Fotografía**: 2026-12-11, tras los planes 049–063 (sincronizada con la purga de cola
> del 049, el **contraataque real** del 054 —doc 012—, el rango de ataque de los planes
> 055–057 —doc 013: CASO A/B/C del movimiento y anillos rojos por `rango_ataque`— y el
> **entorno** de los planes 059–063 —doc 014: `EntornoBatalla`, ciclo día/noche, alcance
> efectivo en el CASO A, bonos de terreno y lluvia en combate y anillos rojos recortados—).
> El código cubre los pasos 003–012 de la guía, el 013 **a medio** (puerta y anillos sí,
> resolución a distancia pendiente) y el 014 **a medio** (alcance efectivo y bonos sí,
> generador de clima pendiente); todos los sistemas están registrados en `main.rs` y
> la batería completa vive en verde: **170 tests, 0 fallos** (`cargo test`).

![Mapa de la carpeta TDD](assets/readme/mapa-tdd.svg)

## Cómo se relaciona con el resto de la documentación

| Documento | Qué pregunta responde | Relación con el TDD |
|---|---|---|
| [GDD](../gdd/readme.md) | ¿Qué **es** el juego? (reglas y números canónicos) | El TDD describe lo que el código hace **hoy**; si una cifra del código difiere del GDD, la página lo dice explícitamente |
| [`doc/arquitectura/`](../arquitectura/readme.md) | ¿**Qué** hay registrado en Bevy? (inventario `archivo:línea`, escritores/lectores, deudas) | El TDD no repite el inventario: enlaza cada página al mapa y a la batería de tests correspondiente |
| [`doc/conceptos/`](../conceptos/hex_grid/readme.md) | ¿**Por qué** funciona? (teoría: rejilla cúbica, ECS, combate) | El TDD enlaza la teoría, no la redibuja |
| [`doc/tests/`](../tests/) | ¿**Quién lo verifica**? (baterías por archivo) | Cada página enlaza las baterías que cubren sus sistemas |
| [`TODO.md`](../../TODO.md) | ¿Qué **falta**? | El TDD cubre solo lo implementado; lo pendiente se enlaza, no se describe |

## Páginas

| Archivo | Cubre | Figuras |
|---|---|---|
| [01-panorama-general.md](01-panorama-general.md) | Los 6 módulos del crate, qué registra `main.rs`, el bucle de un fotograma | `mapa-modulos.svg`, `bucle-sesion.svg` |
| [02-coordenadas-hexagonales.md](02-coordenadas-hexagonales.md) | `HexCoord`, invariante, distancia, vecinos y las dos vías píxel ↔ casilla | `flujo-coordenadas.svg` |
| [03-turnos-y-movimiento.md](03-turnos-y-movimiento.md) | Iniciativa, PA, las puertas del movimiento según el ocupante, fin de turno/ronda y economía | `flujo-de-turno.svg` |
| [04-combate.md](04-combate.md) | Rasgos, altura, flanqueo, contraataque, XP y el pipeline de resolución hasta la baja | `pipeline-resolucion.svg` |
| [05-render-y-picking.md](05-render-y-picking.md) | Picking del clic y los sistemas que espejan la lógica en píxeles | `flujo-input-render.svg` |

## Convenciones de esta carpeta

- Todo en español, como el resto del repo.
- SVGs en ficheros separados bajo `assets/<nombre-del-md>/` (y `assets/readme/`
  para esta guía), con la hoja de estilo de
  [AGENTS.md → «Documentación visual»](../../AGENTS.md): fondo `#0f172a`,
  acentos cian/ámbar/rojo/verde/azul, hexágonos pointy-top.
- Las referencias `archivo:línea` son de la fotografía 2026-12-11; la fuente de
  verdad es `src/` y el mapa que la verifica es
  [`doc/arquitectura/`](../arquitectura/readme.md).
- Las cifras son las del **código actual** cuando difieren del GDD (p. ej.
  `RADIO_HEXAGONO = 50.0` frente a los 40 px del GDD, o los ingresos de casas
  simulados en 30 de oro); cada página lo señala donde aplica.