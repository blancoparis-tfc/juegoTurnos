# control de cámara — paneo, zoom y por qué el picking sigue exacto

Aquí va la **teoría** del control de la `Camera2d` de Hex Tactics: qué se mueve cuando pulsas
`WASD`, qué cambia cuando giras la rueda y por qué ninguna de las dos cosas rompe el picking
hexagonal. Las **cifras de diseño** (550 px/s, zoom 0.45–2.50, factores de rueda, tecla `C`)
viven solo en el [GDD 09 — UI y controles](../../gdd/09-ui-controles.md); esta carpeta explica la
maquinaria, no las reescribe. El procedimiento para construirlo está en el paso
[024](<../../Parte2-motor-ia/024-CONTROL-DE-CÁMARA-(ZOOM-Y-DESPLAZAMIENTO).md>) de la Parte 2 —
esta página es teoría, no una segunda copia del código.

> Estado del código hoy (2026-12-14): **el 024 aún no está implementado**. Existe solo la
> `Camera2d` estática de `configurar_escena` (`src/main.rs:142`, spawn en `:147`, plan 041); la
> matriz de trazabilidad del [GDD](../../gdd/readme.md) marca 024 como 📝 y [`TODO.md`](../../../TODO.md)
> lo lista como prioridad alta. Lo que **sí** funciona hoy es lo que hace el 024 *aditivo*: el
> picking ya tolera una cámara movida — `detectar_clic_tablero` (`src/render_system.rs:179`) y
> `actualizar_previsualizacion_ruta` (`:335`) convierten cursor → mundo con
> `camera.viewport_to_world_2d(...)` **cada frame**, y los tests
> `camara_desplazada_cambia_la_orden_emitida` y `dos_camaras_no_emite_orden` (bloque 3 de la
> [batería de `render_system`](../../tests/bateria-tests-render-system.md)) lo sujetan.

## La cámara en Bevy: tres piezas, dos mandos

`Camera2d` es solo un **marcador** (un `Component` que dice «esta entidad es una cámara 2D»). Lo
que de verdad gobierna la vista son otras dos piezas que conviven con ella:

| Pieza | Qué controla | Qué la mueve |
|---|---|---|
| `Transform.translation` | el **centro de la ventana** en coordenadas de mundo | paneo (`WASD` / flechas) |
| `Projection::Orthographic.scale` | **cuánto mundo** cabe en la ventana | zoom (rueda del ratón) |
| `GlobalTransform` (derivado) | la traducción pantalla ↔ mundo | nada directamente: Bevy lo recalcula cada frame |

De ahí que el 024 tenga exactamente dos sistemas: uno escribe `translation` (teclado) y otro
escribe `scale` (rueda). Nada más.

![la ventana como viewport sobre el tablero: el rectángulo sólido es la vista actual; translation lo centra y la rueda le cambia el tamaño](assets/readme/viewport-sobre-tablero.svg)

## Paneo: `WASD` / flechas

![pipeline del paneo: teclas → dirección → normalize → velocidad × escala × delta → translation](assets/readme/paneo-wasd-flechas.svg)

Cuatro ideas, en el orden en que se aplican:

1. **La dirección es un `Vec2`** con componentes en −1..+1: `W`/`ArrowUp` suman `+1` en `y`,
   `S`/`ArrowDown` restan, `A`/`ArrowLeft` y `D`/`ArrowRight` hacen lo mismo en `x`. Se leen con
   `ButtonInput<KeyCode>` (`pressed`, no `just_pressed`: el paneo es continuo mientras la tecla
   está abajo).
2. **`normalize()`** para que la diagonal no vaya más rápido: `W + D` sin normalizar daría
   dirección `(1, 1)`, de módulo √2 ≈ 1.41 — un 41 % más veloz en diagonal. Normalizar deja el
   módulo a 1 en las ocho direcciones.
3. **`× time.delta_secs()`** convierte «píxeles por fotograma» en «píxeles por segundo»: a 30 FPS
   cada paso mueve el doble que a 60, con lo que la velocidad **en el mundo** es la misma en
   cualquier máquina.
4. **`× ortho.scale`** adapta la rapidez al zoom: cuando alejas la vista para ver el mapa entero,
   cada pulsación debe recorrer más mundo; sin este factor, el paneo se sentiría lentísimo justo
   cuando más hace falta.

Detalle de implementación que el 024 hereda del resto del repo: la consulta es
`Query<(&mut Transform, &Projection), With<Camera2d>>` con `.single_mut()` — **una sola cámara**.
Si algún día hay dos (minimapa del 044), este patrón deja de distinguir y hará falta filtrar por
`Camera` «principal» o por etiqueta.

## Zoom: la rueda del ratón

![pipeline del zoom: MouseWheel → unidad Line/Pixel → scale − impulso → clamp 0.45–2.50, con la regla de scale](assets/readme/zoom-rueda-ortografica.svg)

- En proyección **ortográfica** vale la regla inversa a la intuitiva: **escala menor = más cerca**
  (la ventana recorta menos mundo). Por eso el sistema **resta** el impulso: rueda arriba →
  `scale` baja → zoom in; rueda abajo → `scale` sube → vista panorámica.
- El impulso se **normaliza por unidad de scroll**: un ratón de líneas discretas (`Line`) da
  saltos grandes y un trackpad (`Pixel`) da miles de eventos minúsculos; los factores del GDD
  (×0.12 y ×0.002) hacen que el mismo gesto zoom-ezca lo mismo en ambos dispositivos.
- **`clamp(0.45, 2.50)`** es el seguro: ni tan cerca que los hexágonos desborden la ventana ni tan
  lejos que el tablero desaparezca. Los extremos no son inventados: están en el GDD 09 y son los
  que usa el doc 024.
- La tecla `C` (recentrar `translation` en `(0,0)`) es opcional en el 024; el GDD 09 la lista como
  comodidad.

## Por qué el picking no se rompe

El clic hexagonal nunca compara píxeles de ventana contra píxeles de mundo: pide a la cámara
`viewport_to_world_2d(global_transform, cursor)`, que reconstruye la cadena ventana → viewport →
mundo **con la `Transform` y la `Projection` vigentes de ese frame**. Si la cámara se movió o
escaló, la conversión ya lo tiene en cuenta — el mundo bajo el cursor es el correcto y
`desde_pixel` + redondeo cúbico trabajan igual que siempre. Por eso el GDD 09 puede prometer sin
asteriscos: *«la cámara no rompe el picking: clics y previsualización usan
`viewport_to_world_2d`, exactos a cualquier zoom»*. La cadena completa de espacios (ventana
física → lógica → viewport → mundo) está documentada en
[ecs/camara-y-espacios-de-coordenadas.md](../ecs/camara-y-espacios-de-coordenadas.md) y el
redondeo a casilla en [hex_grid/redondeo-cubico-y-picking.md](../hex_grid/redondeo-cubico-y-picking.md).

## Relacionado

- Contrato de diseño con todas las cifras: [GDD 09 — UI y controles](../../gdd/09-ui-controles.md).
- Procedimiento de construcción: paso [024](<../../Parte2-motor-ia/024-CONTROL-DE-CÁMARA-(ZOOM-Y-DESPLAZAMIENTO).md>);
  dependientes futuros: [044–047](../../Parte5-imagines/) (minimapa y clic que centra la cámara).
- Espacios de coordenadas y la firma exacta de `viewport_to_world_2d`: [ecs/camara-y-espacios-de-coordenadas.md](../ecs/camara-y-espacios-de-coordenadas.md).
- De la posición de mundo a la casilla `(q, r)`: [hex_grid/redondeo-cubico-y-picking.md](../hex_grid/redondeo-cubico-y-picking.md).
- Pruebas que ya sujetan la tolerancia a cámara movida: bloque 3 de [`doc/tests/bateria-tests-render-system.md`](../../tests/bateria-tests-render-system.md).
- Roadmap: [`TODO.md`](../../../TODO.md), «Próximos Pasos Sugeridos» — prioridad alta nº 1.