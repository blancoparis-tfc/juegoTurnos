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

- **`RADIO_HEXAGONO = 50.0`** (`:21`): circunradio en píxeles; de él dependen el
  tamaño del dibujo y la separación entre casillas. Cambiar la cifra reescala el
  tablero entero. **Cifra del código actual**: el GDD fija 40 px
  (`doc/gdd/01-tablero-y-mundo.md`); el radio solo hace zoom, nada más se rompe.
- **`CasillaVisual`** (`:27`) y **`IndicadorRango`** (`:30`): marcadores sin
  datos para encontrar y borrar el suelo y los anillos.
- **`CasillaBajoCursor`** (`:40`): recurso **muerto** — desde el paso 007 el
  picking emite `EventoOrdenMovimiento` y nadie escribe este recurso (deuda 8
  del mapa de arquitectura).

## Los cuatro sistemas

### `dibujar_tablero_inicial` (`:55`, Startup)

Pinta el suelo una sola vez: 9 casillas en un rombo 3×3 (el rango de `q` depende
de `r`: `(0−r)..(3−r)`), una malla `RegularPolygon` pointy-top **compartida** y
dos materiales (llanura verde; la casilla `(0,1)` es colina/marrón). Además
**rellena `TableroTactico`** con el `TipoTerreno` de cada casilla (`:94`) — por
eso el movimiento valida contra un mapa que ya nace poblado. Capa **Z = 0**.

### `detectar_clic_tablero` (`:161`, Update)

Tres salidas anticipadas (sin pulsación, sin ventana/cámara únicas, cursor
fuera) y luego: `viewport_to_world_2d` pasa el clic de píxeles de ventana a
coordenadas de mundo, `desde_pixel` lo convierte en casilla y emite
`EventoOrdenMovimiento`. Debe correr tras la propagación de transformaciones
(hoy va en `Update` sin orden explícito — deuda 2 del mapa).

### `sincronizar_visuales_unidades` (`:127`, Update)

Reescribe el `Transform` **solo** de las entidades con
`Changed<PosicionHex>` (filtro `With<Unidad>` + changed): si nadie movió una
unidad, su ficha no se toca. Capa **Z = 10**, por delante del suelo.

### `actualizar_indicadores_rango` (`:189`, Update)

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

## Verificación

33 tests en [la batería de render](../tests/bateria-tests-render-system.md):
bloque 1 (dibujo del tablero y relleno lógico, 6), bloque 2 (sincronización con
filtros changed, 4), bloque 3 (picking headless sobre `EventoOrdenMovimiento`
con espía, los 4 early-returns y espejo de `y`, 8), bloque 4 (anillos:
limpieza, recorte por mapa, condiciones de salto y **color por bando** del plan
045, 10), bloque 4.c (disco rojo por `rango_ataque` del doc 013 §4: enemiga a
distancia 2, fuera de rango y aliada dentro del disco, 3) y **bloque 4.d del
entorno** (planes 062/063: la guarda reacciona a `EntornoBatalla` y el disco rojo
se recorta al alcance efectivo de noche, 2).