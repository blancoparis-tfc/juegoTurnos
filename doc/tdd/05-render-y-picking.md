# 05 — Render y picking

`src/render_system.rs` es la **capa visual**: no decide nada, solo espeja la
lógica en píxeles (`PosicionHex` sigue siendo la única fuente de verdad de dónde
está cada cosa). **Siete sistemas** y un radio maestro. La teoría de cámaras y
espacios de coordenadas está en
[`doc/conceptos/ecs/camara-y-espacios-de-coordenadas.md`](../conceptos/ecs/camara-y-espacios-de-coordenadas.md);
los comandos diferidos y la detección de cambios, en sus páginas hermanas de
`conceptos/ecs/`.

![Del clic a la ficha](assets/05-render-y-picking/flujo-input-render.svg)

## Piezas

- **`RADIO_HEXAGONO = 50.0`** (`:24`): circunradio en píxeles; de él dependen el
  tamaño del dibujo, la separación entre casillas y el ancho de las barras de vida.
  Cambiar la cifra reescala el tablero entero. **Cifra del código actual**: el GDD
  fija 40 px (`doc/gdd/01-tablero-y-mundo.md`); el radio solo hace zoom, nada más
  se rompe.
- **`CasillaVisual`** (`:30`), **`IndicadorRango`** (`:33`) e
  **`IndicadorRuta`** (`:37`): marcadores sin datos para encontrar y borrar el
  suelo, los anillos y la previsualización de ruta.
- **`BarraVidaRelleno`** (`:45`): marcador de la hija relleno de la barra de vida
  (doc 026); su ancho maestro es `ANCHO_BARRA_VIDA = 1.1·R` (`:40`) y su alto
  `ALTO_BARRA_VIDA = 6.0` (`:41`).
- **`CasillaBajoCursor`** (`:55`): recurso **muerto** — desde el paso 007 el
  picking emite `EventoOrdenMovimiento` y nadie escribe este recurso (deuda 8
  del mapa de arquitectura).
- **`HexagonHoverActual`** (`:60`): recurso con la casilla bajo el cursor este
  fotograma; lo escribe `actualizar_previsualizacion_ruta` (doc 021).

## Los siete sistemas

### `dibujar_tablero_inicial` (`:76`, Startup)

Pinta el suelo una sola vez: el **disco procedural de radio 4** — 61 casillas,
biomas repartidos 21 llanura / 21 bosque / 13 montaña / 6 agua y **9 zonas de
despliegue seguras del GDD 01** (5 aliadas + 4 enemigas, todas forzadas a
Llanura, plan 094) que nunca son Agua (`generar_mapa_procedural` con semilla
ligada al `nivel_mapa_actual`, planes 075/078) — con una malla
`RegularPolygon` pointy-top **compartida** y materiales por bioma. Además
**rellena `TableroTactico`** con el `TipoTerreno` de cada casilla — por eso el
movimiento y el A* validan contra un mapa que ya nace poblado. Capa **Z = 0**.
El rombo 3×3 de la fotografía anterior quedó reemplazado por el disco procedural.

### `detectar_clic_tablero` (`:177`, Update)

Tres salidas anticipadas (sin pulsación, sin ventana/cámara únicas, cursor
fuera) y luego: `viewport_to_world_2d` pasa el clic de píxeles de ventana a
coordenadas de mundo, `desde_pixel` lo convierte en casilla y emite
`EventoOrdenMovimiento`. Va en `Update` con la puerta `run_if(EnCombate)` pero
**sin orden explícito**: su propio docstring pide correr tras la propagación de
transformaciones (`.after(TransformSystems::Propagate)` en `PostUpdate`) — hoy no
lo hace y es la parte viva de la deuda 2 del mapa.

### `sincronizar_visuales_unidades` (`:143`, Update)

Reescribe el `Transform` **solo** de las entidades con
`Changed<PosicionHex>` (filtro `With<Unidad>` + changed): si nadie movió una
unidad, su ficha no se toca. Capa **Z = 10**, por delante del suelo.

### `actualizar_indicadores_rango` (`:205`, Update)

Borra los anillos viejos y redibuja en **dos bucles** sobre casillas existentes
en el mapa de la unidad activa: anillo **cian** en cada vecino **vacío** (radio
1, `Annulus`, alpha 0.55, «puedes mover aquí»); anillo **rojo** en cada casilla
del **disco** `obtener_casillas_en_rango(calcular_rango_efectivo(rango_ataque))`
de la activa (doc 013 §4 + recorte del 014 §3, alpha 0.70, «atacas aquí») que
contenga un enemigo — de noche o con Niebla el disco se recorta al alcance
efectivo y el arquero deja de marcar a distancia 2 (plan 063); aliado → **ningún
anillo** en ninguno de los dos bucles (bloqueado para caminar, y el rojo es solo
de enemigos). Desde el 062 el sistema firma `Res<EntornoBatalla>`: se salta el
trabajo si nada cambió (`q_cambios.is_empty() && !cola.is_changed() &&
!entorno.is_changed()`), si la cola está vacía o si la unidad activa se quedó
**sin PA** — y cuando cae la noche redibuja los anillos recortados aunque nadie
se haya movido. Las tres trazas de diagnóstico están a `trace` a propósito y
**se emiten cada frame** cuando se activan.

### `actualizar_previsualizacion_ruta` (`:324`, Update)

Rastrea el cursor **cada frame** (no solo al clic): pasa el píxel a casilla,
escribe `HexagonHoverActual` y pinta la **previsualización de la ruta A*** bajo
el cursor (docs 020/021, plan 074): borra los `IndicadorRuta` viejos y traza la
ruta de la unidad activa al hover con coste por terreno/clima/casillas ocupadas,
en **verde** si los PA alcanzan y en **naranja** si no.

### `agregar_barras_vida_unidades` (`:436`, Update)

Doc 026 §1 (plan 087): por cada `Added<Unidad>` engancha a su ficha **dos hijas**
— un fondo oscuro y el relleno proporcional (`BarraVidaRelleno`) — con anchura
`1.1·R`, alto 6 y el semáforo de `obtener_color_salud` (`:481`): verde >50 %,
amarillo 25–50 %, rojo <25 %.

### `actualizar_barras_vida` (`:493`, Update)

Doc 026 §2 (plan 088): al dispararse `Changed<Estadisticas>` reescala el relleno
de derecha a izquierda según la vida actual/máxima y repinta el semáforo — el
daño y la curación se ven en el mismo fotograma.

## Verificación

62 tests en [la batería de render](../tests/bateria-tests-render-system.md), en 7
bloques: bloque 1 (nacimiento del mapa procedural y relleno lógico de las 61
casillas, 6 — readaptados el 078 al contrato sin puente 3×3 y el 094 al reparto
21/21/13/6 con las 9 zonas seguras del GDD 01), bloque 2
(sincronización con filtros changed, 4), bloque 3 (picking headless sobre
`EventoOrdenMovimiento` con espía, los 4 early-returns y espejo de `y`, 8),
bloque 4 (anillos: limpieza, recorte por mapa, condiciones de salto y color por
bando, 10) con sus subbloques **4.c** (disco rojo por `rango_ataque` del doc 013
§4, 3) y **4.d** (el indicador reacciona al `EntornoBatalla` y el disco se recorta
al alcance efectivo de noche, planes 062/063, 2), **bloque 5** (previsualización
de ruta A* bajo el cursor: hover → `HexagonHoverActual`, coste por
terreno/clima/ocupadas y color verde/naranja según los PA, 12 — plan 074),
**bloque 6** (nacimiento de las barras de vida: semáforo y las dos hijas, 9 —
plan 087) y **bloque 7** (actualización reactiva de las barras al
`Changed<Estadisticas>`, 8 — plan 088).