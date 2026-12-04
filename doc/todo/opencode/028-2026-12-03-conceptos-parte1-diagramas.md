# 028 - Huecos de conceptos de Parte 1: 12 páginas con diagramas, por importancia

**Fecha:** 2026-12-03

## Contexto

- Cruce de los 19 pasos de `doc/Parte1-Esqueleto/` con lo ya documentado en `doc/conceptos/` (18 páginas en `ecs/`, `hex_grid/`, `sistema_combate/`). Los conceptos de 002–004 están cubiertos; los pasos **006–019 tienen huecos**.
- El código va por ~005–013 escrito (`hex_grid`, `game_systems`, `combat_system`, `render_system` con 57 tests), pero los próximos pasos a implementar son **006–009** (cámara + picking + movimiento con ratón + anillos + turnos). Por eso la prioridad 🔴 coincide con lo que esos pasos consumen.
- Este plan es **solo documentación**: no se toca `src/` ni se implementan los pasos. Cada página nueva enlaza a sus pasos de origen y al GDD; los **números de diseño viven solo en el GDD** (regla de `AGENTES.md`) — los conceptos explican el *por qué* y enlazan las cifras.
- Anti-duplicación: la geometría cúbica y `a_pixel` ya están en `doc/conceptos/hex_grid/` (no redibujar); el centinela en `ecs/el-centinela-imposible.md`; el anillo de radio 1 en `sistema_combate/flanqueo-colectivo.md`.

| Paso | Concepto que le falta | Prioridad |
|---|---|---|
| 006–007 | redondeo cúbico + picking, cámara y espacios de coordenadas | 🔴 |
| 005/008/010/017 | detección de cambios `Changed<T>` / `Added<T>` | 🔴 |
| 008/013 | discos y anillos de rango (radio N) | 🔴 |
| 009/011 | cola de iniciativa y ciclo turno/ronda | 🔴 |
| 010/012/014 | clic contextual, guardia y anti‑recursión, stacking de modificadores | 🟡 |
| 015–019 | Serde/RON, curva de nivel, HUD `bevy::ui`, capas Z | 🟢 |

---

## Fase 1 — 🔴 lo que necesitan los pasos 006–009

### 1.1 `conceptos/hex_grid/redondeo-cubico-y-picking.md` (paso 006)

- [x] Página: la inversa de `a_pixel` (despejar `q, r` de la proyección), **redondeo cúbico** (`cube_round`: redondear las tres, corregir la que más se desvió), por qué redondear ejes sueltos rompe el invariante `q + r + s = 0`, y a qué casilla pertenece realmente un punto entre centros (diagramas de Voronoi hexagonal). — 2026-12-04
- [x] Dejar constancia con enlace, no repetir: la directa `a_pixel` y su geometría ya están en el [readme de hex_grid](../../conceptos/hex_grid/readme.md); la precisión flotante en [derivaAcumulativa.md](../../conceptos/hex_grid/derivaAcumulativa.md). — 2026-12-04
- [x] SVG en `conceptos/hex_grid/assets/redondeo-cubico-y-picking/`: — 2026-12-04
  - `plano-partido-en-hexes.svg` — el plano de píxeles dividido en las celdas de «a qué hex pertenece este punto»: centro, vértice equidistante de 3 hexes, arista.
  - `redondeo-independiente-vs-cubico.svg` — un punto que redondeado eje a eje da `(1, -1, 0)` + error que rompe `q+r+s=0`, al lado del `cube_round` que corrige la componente con mayor desviación (con las tres desviaciones calculadas y marcadas).
  - `inversa-de-a-pixel.svg` — despeje de las dos fórmulas (`r` desde `y`, `q` desde `x` y `r`), flechas análogas a las del `a-pixel.svg` del readme pero en sentido inverso.
- [x] Actualizar el readme de `hex_grid`: la frase «Su inversa —píxel → hex con redondeo cúbico, paso 006— todavía no está implementada» pasa a enlazar la página nueva, y añadir la fila a la tabla «Documentación de esta carpeta». — 2026-12-04

### 1.2 `conceptos/ecs/camara-y-espacios-de-coordenadas.md` (paso 006)

- [x] Página: el pipeline ventana → viewport → mundo (`viewport_to_world_2d`, el offset del centro de la ventana), la `Camera2d` ortográfica por defecto de Bevy 0.20 (tamaño = píxeles lógicos, `y` hacia arriba — mismo criterio que el signo `−` de `a_pixel`), y el hecho actual: **`main.rs` no spawnea ninguna cámara** (flag del TODO), por lo que el picking del 006 no funcionará hasta registrarla. — 2026-12-04
- [x] SVG en `conceptos/ecs/assets/camara-y-espacios-de-coordenadas/`: — 2026-12-04
  - `ventana-viewport-mundo.svg` — tres rectángulos anidados (ventana, viewport, recta de mundo) con los orígenes marcados (arriba‑izquierda en píxeles, centro en mundo) y las dos transformaciones nombradas.
  - `camara-off-screen-un-dia.svg` — el hex `(0,0)` proyectado con `a_pixel(50)` frente al clic que el ratón reporta, mostrando el desplazamiento que `viewport_to_world_2d` corrige (tablero pointy-top radio 15, fórmula de `AGENTES.md`).

### 1.3 `conceptos/ecs/deteccion-de-cambios.md` (pasos 005, 008, 010, 017)

- [x] Página: qué son los *change ticks* de `bevy_ecs` (verificado en la fuente de 0.20.1, no de memoria), `Changed<T>` / `Added<T>` / `Ref<T>` / `is_changed()`, por qué «recién añadido cuenta como cambiado» (enlaza [el-centinela-imposible.md](../../conceptos/ecs/el-centinela-imposible.md) en vez de repetir el caso), y el patrón reactivo «solo redibuja cuando cambia» de 005/008 y el `Changed<Experiencia>` previsto del 017. — 2026-12-04
- [x] Enlazar la prueba existente: los tests `sin_cambio_no_vuelve_a_mover` y `cambio_de_posicion_mueve_el_sprite` y su diagrama [render-sincronizar-antes-despues.svg](../../tests/bateria-tests/render-sincronizar-antes-despues.svg) — no redibujar el ejemplo. — 2026-12-04
- [x] SVG en `conceptos/ecs/assets/deteccion-de-cambios/`: — 2026-12-04
  - `ticks-linea-del-tiempo.svg` — fotogramas `update()` 1..4 en el eje, marcas de «se mutó aquí» y de «sistema con `Changed` corre aquí», y cómo cada sistema recuerda *su* último tick leído (por eso el mismo cambio no se procesa dos veces).
  - `added-vs-changed.svg` — tres columnas (spawn con `Added<T>`, mutación posterior, sin tocar) x dos filtros, con los resultados ✓/✗ de cada celda.

### 1.4 `conceptos/hex_grid/discos-y-anillos-de-rango.md` (pasos 008, 013)

- [x] Página: la diferencia **disco** (`distancia_a ≤ N`, movimiento y alcance) vs **anillo** (`= N`, flanqueo); conteos 1, 7, 19, 37 (fórmula `3N(N+1)+1` para el disco); las dos formas de generarlo (recorrer el bounding box cúbico filtrando por distancia vs espiral de cascos), con la del bounding box como la del código previsible de `obtener_casillas_en_rango`; recorte por casillas inexistentes del `HashMap` (mismo límite que el anillo de flanqueo). — 2026-12-04
- [x] Enlazar, no repetir: anillo de radio 1 → [flanqueo-colectivo.md](../../conceptos/sistema_combate/flanqueo-colectivo.md); métrica y desigualdad triangular → [readme de hex_grid](../../conceptos/hex_grid/readme.md) y [desigualdadTriangular.md](../../conceptos/hex_grid/desigualdadTriangular.md). — 2026-12-04
- [x] SVG en `conceptos/hex_grid/assets/discos-y-anillos-de-rango/`: — 2026-12-04
  - `disco-vs-anillo-radio-2.svg` — mismo centro, dos paneles: las 19 casillas del disco coloreadas por distancia (cian 0–1, azul 2) frente a solo los 12 cascos del anillo (borde ámbar).
  - `bounding-box-cubico.svg` — el rectángulo cúbico `[-2..2]²` con las casillas que se descartan por distancia (tachadas con ✗) y las que sobreviven, mostrando que el filtro es gratis.
  - `anillo-recortado-por-mapa.svg` — anillo de ataque sobre un borde de mapa irregular (`HashMap`): los cascos que no existen en el tablero no generan indicador (previene el bug de anillos sobre el vacío en 008/013).

### 1.5 `conceptos/turnos/` — carpeta nueva con `readme.md` + `cola-de-iniciativa.md` (pasos 003, 009, 011)

- [x] Crear `conceptos/turnos/readme.md` como guía (convención de `conceptos/`): qué es la `ColaIniciativa` (orden por velocidad recalculado por ronda, `indice_actual`), el ciclo turno → cola agotada → `EventoFinRondaGlobal` (economía + recarga de PA) y su relación con `game_systems.rs` (que ya tiene `calcular_linea_de_tiempo`). — 2026-12-04
- [x] Página `cola-de-iniciativa.md`: entidades como referencias dentro del recurso (el `despawn` no borra entradas: por qué `limpiar_cola_iniciativa` del 011 es obligatorio o hay turnos fantasma / *index out of bounds*), qué pasa si el índice apunta a un muerto, y por qué el orden por velocidad recalcula cada ronda. — 2026-12-04
- [x] SVG en `conceptos/turnos/assets/`: — 2026-12-04
  - `readme/linea-de-tiempo-velocidad.svg` — barra de ronda con los turnos asignados por velocidad (ejemplo 6:3:1 en 10 slots, estilo tablero simple de cajas, no hexes), marcando el cierre de ronda.
  - `readme/ciclo-turno-ronda.svg` — diagrama de estados: turno de unidad → `EventoFinTurno` → siguiente índice → cola vacía → `EventoFinRondaGlobal` (💰 + PA) → nueva línea de tiempo.
  - `cola-de-iniciativa/cola-con-muerto.svg` — la cola con 4 entidades, una tachada en rojo (`despawn` ya ejecutado), el `indice_actual` señalándola y el fallo resultante si no se purgó; al lado la cola limpia con el índice reajustado (⚠ sin tofu).

---

## Fase 2 — 🟡 antes de atacar 010–014

### 2.1 `conceptos/sistema_combate/guarda-y-contraataque.md` (paso 012)

- [x] Página: el estado `EstadoGuardia` (ya en `combat_system.rs`), la regla del 75 % y la bandera `es_contraataque`; **por qué no hay bucle infinito** (el contraataque no pone guardia / no vuelve a contraatacar), y el `commands.queue` como mecanismo — enlazando [comandos-diferidos.md](../../conceptos/ecs/comandos-diferidos.md) en vez de repetir la cola diferida. — 2026-12-04 *(nota: `EstadoGuardia` está en `game_systems.rs:37-39`, no en `combat_system.rs`, y es un componente huérfano 💡 — la página lo dice explícitamente y enlaza GDD 12-futuro A15)*
- [x] SVG en `conceptos/sistema_combate/assets/guarda-y-contraataque/`: — 2026-12-04
  - `bucle-bloqueado.svg` — cadena A→B→(contra)→… con la puerta `es_contraataque` cerrando la recursión (segundo intento tachado en rojo).
  - `estados-guardia.svg` — estados (Sin guardia / En guardia / Última guardia) con las transiciones por ataque, turno propio y contraataque consumido.

### 2.2 `conceptos/sistema_combate/intencion-contextual-del-clic.md` (pasos 007, 010)

- [x] Página: un clic = tres intenciones según contenido de la casilla (vacía→mover, aliado→bloqueo, enemigo→atacar), por qué la entrada se emite como **mensaje de orden** desacoplado (`EventoOrdenMovimiento`/`EventoAtaque`) y la validación triple del 007 vive en el lado de reglas; enlazar [cadena-de-mensajes.md](../../conceptos/sistema_combate/cadena-de-mensajes.md). — 2026-12-04
- [x] SVG en `conceptos/sistema_combate/assets/intencion-contextual-del-clic/`: — 2026-12-04
  - `un-clic-tres-ramas.svg` — diagrama de decisión (clic → ¿existe la casilla? → ¿contiene unidad? → bando) con las tres salidas en los acentos de estilo (cian/azul/rojo).
  - `prioridad-en-casilla-ocupada.svg` — tablero pointy-top radio 15: la casilla clicada contiene un aliado → rama bloqueo (no ataque); la misma posición con enemigo → ataque.

### 2.3 `conceptos/sistema_combate/stacking-de-modificadores.md` (paso 014)

- [x] Página: cómo se combinan los multiplicadores cuando 014 añade terreno/clima/día-noche al pipeline actual (ordinales aditivos dentro de cada categoría, producto entre categorías, dónde va `round()` y el suelo `max(1)`); **las cifras concretas (+5/+8 cobertura, −20 % lluvia…) se citan enlazando el GDD**, no se copian como fuente. Avisar del riesgo de desync GDD↔código y enlazar el `pipeline-dano.svg` del readme de `sistema_combate` (extenderlo, no redibujar el tramo ya dibujado). — 2026-12-04
- [x] SVG en `conceptos/sistema_combate/assets/stacking-de-modificadores/`: — 2026-12-04
  - `pipeline-con-entorno.svg` — el pipeline actual (triángulo → altura → flanqueo → defensa → suelo) con las tres etapas nuevas de entorno insertadas en su punto exacto.
  - `aditivo-vs-multiplicativo.svg` — dos formas de combinar dos bonos del 25 % (×1.50 vs ×1.25·1.25=1.5625) y por qué el orden de operaciones cambia el entero final tras `round()`.

---

## Fase 3 — 🟢 se escribe al llegar a su paso (no bloquea nada)

- [x] 3.1 `conceptos/ecs/serializacion-serde-ron.md` (015–016): qué se serializa (campaña ≠ estado de batalla), `#[derive(Serialize/Deserialize)]`, formato RON y versionado del guardado. SVG: `capa-campana-vs-batalla.svg` (qué sobrevive a F5 y qué no), `flujo-f5-f9.svg`. — 2026-12-04 *(el versionado no existe en el diseño: la página documenta el agujero que abre 016 al añadir `fatiga` y los mecanismos `#[serde(default)]` / cabecera `version`, dejando la decisión al GDD)*
- [x] 3.2 `conceptos/sistema_combate/curva-de-nivel.md` (017–018): umbral y detección con `Changed<Experiencia>` (enlaza 1.3); cifras enlazando el GDD; enlazar [reparto-de-xp.md](../../conceptos/sistema_combate/reparto-de-xp.md) para la otra mitad. SVG: `escalera-umbral.svg` (XP acumulada vs nivel). — 2026-12-04 *(el SVG no duplica la escalera canónica del GDD: muestra la mecánica del fotograma — while multi-peldaño, excedente y orden de registro— y enlaza `curva-niveles.svg` del GDD)*
- [x] 3.3 `conceptos/ecs/hud-bevy-ui.md` (019): Nodos/FlexBox/Text y binding reactivo, página estilo `el-sprite`. SVG: `arbol-nodos-hud.svg`, `flujo-reactivo-hud.svg`. — 2026-12-04 *(API de `bevy_ui` 0.20.1 verificada en la fuente: `Text(pub String)` widget/text.rs:128, campos `Node` ui_node.rs:485+, raíz de UI = nodo sin padre → cámara por defecto ui_node.rs:3403-3408, `UiStack`/`ZIndex` stack.rs:20-38)*
- [x] 3.4 *Menor*: sección «capas Z y orden de dibujo» en el readme de `hex_grid` (Z=0/5/10 de 005/008/010) — sin página nueva; el centinela ya roza el tema. — 2026-12-04 (carriles 0/5/10 con referencias a código 005/008, jerarquía completa enlazada al GDD 01 y su `capas-z.svg`, aviso del Z=999 centinela)

---

## Cierre transversal

- [x] `conceptos/ecs/readme.md`: enlazar las páginas nuevas (detección de cambios, cámara, serialización) en su lista de lectura. — 2026-12-04 (las tres en la tabla de la carpeta)
- [x] `conceptos/sistema_combate/readme.md` y `conceptos/hex_grid/readme.md`: filas nuevas en sus tablas de «Documentación de esta carpeta». — 2026-12-04 (hex_grid: redondeo + discos; sistema_combate: guarda, clic, stacking)
- [x] Desde la guía: enlazar los conceptos 🔴 desde los pasos correspondientes solo si el paso se toca (no reescribir pasos históricos en masa). — 2026-12-04 (ningún paso fue tocado esta sesión: nada que enlazar)
- [x] Un commit por página o bloque, estilo repo (`docs conceptos: …`); commits locales, **sin push** (lo decide el humano). — 2026-12-04 (028→7031d4d, cámara 053030e, cambios 6471c96, turnos 8fb4e15, guarda d0ab7e6, clic 4beadac, stacking 50f93d5, registro de 1.1 49eba5d)
- [x] Extra opcional si esta sesión toca enlaces de batería: arreglar los ~8 enlaces a `bateria-tests-combat-system.md` que quedaron rotos al moverse a `doc/tests/bateria-tests/` (anotado en el plan 027). — 2026-12-04 (9 enlaces en 8 md de conceptos corregidos; los planes históricos se dejan tal cual)

## Verificación (obligatoria antes de firmar casillas, regla de `AGENTES.md`)

- [x] Cada SVG nuevo parsea como XML y tiene `viewBox` + `width="100%"`: `([xml](Get-Content …))` en PowerShell. — 2026-12-04 (24 SVG de la sesión, incluidos los 5 de Fase 3: todos OK)
- [x] Pasar `python doc/tests/medir-svg.py` sobre los SVG nuevos: sin desbordes de lienzo/caja ni solapes (fuera ~5 % conservador). — 2026-12-04 (todos OK tras corregir desbordes detectados)
- [x] Todas las rutas `![]()` y `[]()` de cada md nuevo y tocado resuelven a archivo existente (comprobar con script o grep manual). — 2026-12-04 (verificado md a md con Test-Path; solo quedan colgantes los planes de Fase 3, que no se escriben hasta su paso)
- [x] Revisión **visual** de los SVG en navegador (Edge headless sobre `python -m http.server`): sin recortes, desbordes, solapamientos ni glifos tofu (evitar ☾ ① ② ③; ✓ ✗ ▲ · «» son seguros). — 2026-12-04 (revisados vía Playwright + http.server en lotes de `_revision_svg.html`; corregido un 💡 tofu en estados-guardia.svg)
- [x] Números de diseño citados solo como enlace al GDD; si se muestra una cifra del código actual que difiera, decirlo explícitamente. — 2026-12-04 (stacking: diferencias código↔GDD declaradas; turnos: cifras vía enlace GDD 02)
- [x] APIs de Bevy verificadas contra la fuente de 0.20.1 (crates en `~/.cargo/registry`), especialmente *change ticks* y `viewport_to_world_2d`. — 2026-12-04 (citas línea a línea en cámara y detección; `Commands::queue`/`Command`/`write_message` verificadas para guarda)
- [x] Firmar cada casilla `[x]` con `— AAAA-MM-DD` al dejarla verificada; este archivo se actualiza en la propia sesión. — 2026-12-04
