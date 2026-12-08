# 05 — Render y picking

`src/render_system.rs` es la **capa visual**: no decide nada, solo espeja la
lógica en píxeles (`PosicionHex` sigue siendo la única fuente de verdad de dónde
está cada cosa). Cuatro sistemas y un radio maestro. La teoría de cámaras y
espacios de coordenadas está en
[`doc/conceptos/ecs/camara-y-espacios-de-coordenadas.md`](../conceptos/ecs/camara-y-espacios-de-coordenadas.md);
los comandos diferidos y la detección de cambios, en sus páginas hermanas de
`conceptos/ecs/`.

![Del clic a la ficha](assets/05-render-y-picking/flujo-input-render.svg)

## Piezas

- **`RADIO_HEXAGONO = 50.0`** (`:20`): circunradio en píxeles; de él dependen el
  tamaño del dibujo y la separación entre casillas. Cambiar la cifra reescala el
  tablero entero. **Cifra del código actual**: el GDD fija 40 px
  (`doc/gdd/01-tablero-y-mundo.md`); el radio solo hace zoom, nada más se rompe.
- **`CasillaVisual`** (`:26`) y **`IndicadorRango`** (`:29`): marcadores sin
  datos para encontrar y borrar el suelo y los anillos.
- **`CasillaBajoCursor`** (`:39`): recurso **muerto** — desde el paso 007 el
  picking emite `EventoOrdenMovimiento` y nadie escribe este recurso (deuda 8
  del mapa de arquitectura).

## Los cuatro sistemas

### `dibujar_tablero_inicial` (`:54`, Startup)

Pinta el suelo una sola vez: 9 casillas en un rombo 3×3 (el rango de `q` depende
de `r`: `(0−r)..(3−r)`), una malla `RegularPolygon` pointy-top **compartida** y
dos materiales (llanura verde; la casilla `(0,1)` es colina/marrón). Además
**rellena `TableroTactico`** con el `TipoTerreno` de cada casilla (`:93`) — por
eso el movimiento valida contra un mapa que ya nace poblado. Capa **Z = 0**.

### `detectar_clic_tablero` (`:160`, Update)

Tres salidas anticipadas (sin pulsación, sin ventana/cámara únicas, cursor
fuera) y luego: `viewport_to_world_2d` pasa el clic de píxeles de ventana a
coordenadas de mundo, `desde_pixel` lo convierte en casilla y emite
`EventoOrdenMovimiento`. Debe correr tras la propagación de transformaciones
(hoy va en `Update` sin orden explícito — deuda 2 del mapa).

### `sincronizar_visuales_unidades` (`:126`, Update)

Reescribe el `Transform` **solo** de las entidades con
`Changed<PosicionHex>` (filtro `With<Unidad>` + changed): si nadie movió una
unidad, su ficha no se toca. Capa **Z = 10**, por delante del suelo.

### `actualizar_indicadores_rango` (`:188`, Update)

Borra los anillos viejos y redibuja los anillos de los 6 vecinos **existentes
en el mapa** de la unidad activa, **pintando por ocupante** (desde el plan 045,
mismo contrato que el movimiento): vecino vacío → anillo **cian** (`Annulus`,
alpha 0.55, «puedes mover aquí»); enemigo → anillo **rojo** (alpha 0.70,
«atacas aquí»); aliado → **ningún anillo** (bloqueado). Se salta el trabajo si
nada cambió (`q_cambios.is_empty() && !cola.is_changed()`), si la cola está
vacía o si la unidad activa se quedó **sin PA**. Las tres trazas de diagnóstico
están a `trace` a propósito y **se emiten cada frame** cuando se activan.

## Verificación

28 tests en [la batería de render](../tests/bateria-tests-render-system.md):
bloque 1 (dibujo del tablero y relleno lógico, 6), bloque 2 (sincronización con
filtros changed, 4), bloque 3 (picking headless sobre `EventoOrdenMovimiento`
con espía, los 4 early-returns y espejo de `y`, 8) y bloque 4 (anillos:
limpieza, recorte por mapa, condiciones de salto y **color por bando** del plan
045 —cian mover, rojo atacar, aliado sin anillo—, 10).