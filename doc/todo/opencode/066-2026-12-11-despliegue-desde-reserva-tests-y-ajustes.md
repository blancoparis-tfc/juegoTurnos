# Plan 066 — Despliegue desde reserva: tests nuevos, ajustes y sincronización del mapa

> Fecha: 2026-12-11 · Estado: ✅ completado · Puerta de entrada: cambios sin commitear del humano
> sobre `src/save_system.rs` y `src/main.rs` (sistema nuevo `desplegar_desde_reserva` +
> `configurar_escena` recortada a cámara y enemigo), pedidos como «revisa save_system.rs y
> main.rs, actualiza los tests para los métodos nuevos o modificados y ajusta los que hay».
> Decisiones del humano en la sesión: **arreglar el bug de fatiga** (usar `velocidad_efectiva`)
> y **corregir producción la elevación** (el desplegado en `(0,1)`, que es Montana en el
> tablero, nace con `Elevacion::Colina`).

## Contexto

Tras el commit `e14b2de` (plan 065) el humano añadió, sin commitear:

- `desplegar_desde_reserva` (`save_system.rs`): sistema de `Startup` que lee
  `campana_guardad.ron` (si existe, sobrescribe `DatosCampana` y la tesorería), crea la
  escuadra base si la reserva está vacía (oro 50) y despliega los veteranos en `(0,1)`,
  `(0,2)` y `(-1,2)`.
- `configurar_escena` ya solo spawnea cámara + enemigo `(1,0)`; las tropas del jugador
  vienen de la reserva.
- Cadena de `Startup` en `main.rs`: `configurar_escena → dibujar_tablero_inicial →
  desplegar_desde_reserva → calcular_linea_de_tiempo`.

Estado verificado con `cargo test` antes de tocar nada: **173 pasan, 7 fallan** (todos en
`main::tests`, los que dan por spawnear `configurar_escena` héroe y soldado) y un warning
nuevo: `unused variable: velocidad_efectiva` — el sistema calcula la velocidad con fatiga
pero spawnea con la original.

## Decisiones (acordadas con el humano)

1. **Bug de fatiga**: el spawn usará `velocidad_efectiva` (fatiga > 0 → −2 velocidad, mínimo 1).
2. **Elevación**: `desplegar_desde_reserva` añade `Res<TableroTactico>` y mapea el terreno de
   la casilla de despliegue: `Montana → Elevacion::Colina`, resto → `Llanura`. Así `(0,1)`
   (colina del tablero) vuelve a dar al héroe el +15 % de altura y las cifras históricas del
   doc 010 §4 (30 de daño, enemigo a 20 HP) se mantienen.
3. **Andamiaje de disco compartido**: el guardián `GuardiánDisco` pasa a un módulo
   `#[cfg(test)] pub(crate)` de `save_system` para que `main::tests`, que también ejecuta
   `desplegar_desde_reserva` (lee disco), se serialice con el mismo mutex.

## Fase 1 — Código de producción (`src/save_system.rs`)

- [x] `velocidad_efectiva` usada en el `Estadisticas` del spawn (fatiga −2, mínimo 1). — 2026-12-11
- [x] `desplegar_desde_reserva` recibe `Res<TableroTactico>` y deriva la elevación del
      terreno de la casilla (`Montana → Colina`, resto `Llanura`); imports de
      `TableroTactico` y `TipoTerreno`. — 2026-12-11
- [x] Andamiaje de disco (`mutex_disco`, `limpiar_archivo_guardado`, `GuardiánDisco`,
      `disco_aislado`) movido a `#[cfg(test)] pub(crate) mod andamiaje_disco`; `mod tests`
      lo importa. — 2026-12-11

## Fase 2 — Tests nuevos de `desplegar_desde_reserva` (bloque 4 de `save_system`)

- [x] `sin_archivo_despliega_la_escuadra_base`: sin `.ron`, reserva vacía → oro y tesorería
      50, 2 veteranos, unidades en `(0,1)`/`(0,2)` con PA 2/2, mantenimiento 0/10, héroe con
      elevación **Colina** y soldado Llanura, `Transform` en el píxel con Z=10. — 2026-12-11
- [x] `con_archivo_carga_y_despliega_la_reserva`: `.ron` con 3 veteranos y oro 120 →
      `DatosCampana` y tesorería sobrescritos, 3 unidades en las tres zonas en orden. — 2026-12-11
- [x] `fatiga_resta_velocidad_al_desplegar`: veterano con velocidad 3 y fatiga 1 despliega
      con velocidad 1 (tope del mínimo). — 2026-12-11
- [x] `reserva_mas_larga_que_las_zonas_despliega_solo_tres`: 4 veteranos → 3 unidades. — 2026-12-11
- [x] `archivo_corrupto_despliega_escuadra_base`: basura en disco → escuadra base, sin panic. — 2026-12-11
- [x] `cargo test` en verde (**185** = 180 + 5). — 2026-12-11

## Fase 3 — Ajustar los 7 tests fallidos de `main::tests`

- [x] `app_escena()` inicializa también `DatosCampana`; los 7 tests registran la cadena real
      `configurar_escena → dibujar_tablero_inicial → desplegar_desde_reserva →
      calcular_linea_de_tiempo` y adquieren el guardián de disco. — 2026-12-11
- [x] `la_escena_crea_camara_y_tres_unidades`: sigue 3 unidades, pero «escuadra de la
      reserva + enemigo». — 2026-12-11
- [x] `el_heroe_y_el_soldado_tienen_sus_estadisticas`: mismas cifras (15/10, mantenimiento,
      PA 2/2, Z=10) + aserto de elevación Colina/Llanura. — 2026-12-11
- [x] `las_fichas_usan_malla_y_materiales_creados`: 3 mallas (tablero + círculo del enemigo +
      círculo de la reserva) y **5** materiales (llanura y colina del tablero + rojo, azul,
      verde) — los 2 del tablero se sumaron al recuento. — 2026-12-11
- [x] `la_cadena_de_startup_ordena_la_iniciativa`, `toda_unidad_de_la_escena_lleva_experiencia`,
      `el_enemigo_de_la_escena_muere_en_dos_golpes` (30/20 HP y 60 XP históricos) y
      `el_heroe_activo_muere_y_el_turno_pasa_al_enemigo`: solo cambian registro y guardián;
      en el último, la colina da +8 de defensa por terreno (Montana) y el golpe baja a 1,
      así que la herida previa pasa de 5 a 1 HP. — 2026-12-11
- [x] `cargo test` en verde (180/180) y `cargo check` sin el warning de `velocidad_efectiva`.
      — 2026-12-11

## Fase 4 — Baterías documentadas y SVGs (regla 1:1)

- [x] 5 SVGs nuevos `doc/tests/bateria-tests/save-<test>.svg` (hoja de estilo común). — 2026-12-11
- [x] `doc/tests/bateria-tests-save-system.md`: bloque 4 con sus filas y figura; recuentos y
      tabla de andamiaje actualizados. — 2026-12-11
- [x] `doc/tests/bateria-tests-main.md`: filas y texto de los 7 tests ajustados a la escena
      nueva (la reserva despliega, `configurar_escena` solo cámara y enemigo); repasar los
      SVGs `main-*.svg` que afirmen lo contrario y corregirlos. — 2026-12-11
- [x] `python doc/tests/verificar-1a1.py` en verde; revisión visual de los SVGs tocados
      (corregido el solape de etiquetas «héroe»/«arquero» en `save-sin_archivo_*.svg`). — 2026-12-11

## Fase 5 — Mapa de arquitectura, TODO y cierre

- [x] `doc/arquitectura/readme.md`: fila de `desplegar_desde_reserva` (línea real), cadena de
      `Startup` a 4 sistemas, fila de `configurar_escena` (cámara + enemigo), lector nuevo de
      `TableroTactico`, **deuda 13 cerrada**, fotografía y recuentos del pie. — 2026-12-11
- [x] Figuras: `mapa-general.svg`, `recursos-y-mensajes.svg` y `componentes-unidad-casilla.svg`
      según cambie el grafo; verificación visual en navegador (sin desbordes ni solapes). — 2026-12-11
- [x] `TODO.md`: nota del despliegue de veteranos (doc 016) con fecha y referencia al plan 066. — 2026-12-11
- [x] Firma de este archivo con fecha y commit. — 2026-12-11