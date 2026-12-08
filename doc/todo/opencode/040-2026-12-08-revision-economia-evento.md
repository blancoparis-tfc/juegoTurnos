# Plan 040 — Revisión de `sistema_economia_ronda` tras pasar a evento: tests y documentación

Fecha: 2026-12-08
Origen: cambio del humano sin revisar — `sistema_economia_ronda` ahora trabaja con
`EventoFinRondaGlobal` (cierra la deuda 11 del plan 038). Tarea: revisar el cambio, adaptar los
tests a la nueva lógica y actualizar la documentación.

## Estado actual (inspección 2026-12-08)

**Cambio en `src/game_systems.rs:169-213`** — nueva firma:

```rust
pub fn sistema_economia_ronda(
    mut eventos_fin_ronda: MessageReader<EventoFinRondaGlobal>,  // NUEVO
    query: Query<&EconomiaUnidad, With<Unidad>>,
    mut tesoreria: ResMut<TesoreriaJugador>,
    mut query_pa: Query<&mut PuntosAccion, With<Unidad>>,
)
```

Por cada evento leído: mantenimiento de no-héroes, ingresos simulados de casas (+30), balance
neto en `TesoreriaJugador.dinero`, guarda de bancarrota (`< 0` → 0 + ⚠️ warn) y reset de PA
(`actuales = maximos`).

**Efectos en cascada ya visibles**:

| # | Hecho | Estado |
|---|---|---|
| 1 | `main.rs` ya registra `sistema_economia_ronda` en `Update` (9 sistemas; siguen fuera `dibujar_tablero_inicial` y `calcular_linea_de_tiempo`) | hecho por el humano |
| 2 | Test `economia_fin_de_ronda_cobra_y_reseta_puntos` (game_systems.rs:771) **FALLA**: registra el sistema pero no emite el evento → el bucle no corre → `dinero` queda 0 (assert en la línea 806). `cargo test game_systems`: 16/17, 1 roja | 🔴 hay que adaptarlo |
| 3 | Log duplicado en el bucle: dos `info!` por evento (💰 «Balance de Ronda» :189 y plano «Fin de ronda —» :205) — artefacto de mezcla; la convención del repo es el de emojis | 🟡 deduplicar |
| 4 | Comentario obsoleto `main.rs:55`: «`EventoFinRondaGlobal` … (aún sin consumidor)» — ya tiene consumidor | 🟡 corregir |
| 5 | Comentario obsoleto `game_systems.rs:930`: «es el disparador futuro de la economía» — ya es disparador real | 🟡 corregir |
| 6 | Deuda 11 del mapa ECS (`EventoFinRondaGlobal` sin lector) y filas de `sistema_economia_ronda`/`EventoFinRondaGlobal` desfasadas | 🟡 sincronizar |

API verificada contra Bevy 0.20.1 (bevy-manual): `World::write_message<M>(&mut self, message: M)
-> Option<MessageId<M>>` — la forma más limpia de emitir el evento desde los tests.

## Tareas

- [x] **Fase 0 — firmada — 2026-12-08** — Revisión del cambio y limpieza mínima**:
  - [x] Repasar el diff de `sistema_economia_ronda` contra HEAD (`git diff`) y confirmar la
    lógica evento↔llamada-directa (mantenimiento, ingresos 30, bancarrota, reset PA).
  - [x] Deduplicar el log del bucle: dejar el `info!` con emoji (💰 «Balance de Ronda», :189)
    y quitar el plano «Fin de ronda —» (:205-211); conservar el ⚠️ de bancarrota.
  - [x] Corregir los comentarios obsoletos: `main.rs:55` («aún sin consumidor» → tiene lector)
    y `game_systems.rs:930` («disparador futuro» → disparador real).
  - [x] `cargo check` en verde.

- [x] **Regla 1:1 de este plan** — cumplida — 2026-12-08: **todo test modificado o creado lleva su diagrama SVG
  explicativo** (antes/después del estado, el mensaje que dispara el sistema y las aserciones).
  Los 4 tests de la Fase 1 tienen figura propia; ninguna fila de la tabla 1:1 de la batería se
  queda sin figura y ninguna figura existe sin test.

- [x] **Fase 1 — firmada — 2026-12-08** — Tests adaptados a la lógica por evento** (`game_systems::tests`):
  - [x] `economia_fin_de_ronda_cobra_y_reseta_puntos` (MODIFICADO): emitir el evento con
    `app.world_mut().write_message(EventoFinRondaGlobal)` antes del `update()`; mismos asserts
    (dinero 18, PA al máximo). Actualizar el doc-comment (ya no es «llamada directa»).
    → Diagrama: redesenar `juego-economia_fin_de_ronda_cobra_y_reseta_puntos.svg` (la figura
    actual muestra la lógica previa al evento: añadir la píldora del mensaje
    `EventoFinRondaGlobal` → `sistema_economia_ronda` y el flujo evento→balance→reset PA).
  - [x] `la_economia_no_actua_sin_fin_de_ronda` (NUEVO): sin evento → dinero 0 y PA intactos
    (contrato negativo: el bucle del `MessageReader` no corre en vacío).
    → Diagrama: `juego-la_economia_no_actua_sin_fin_de_ronda.svg` (frame sin mensaje: tesorería
    y PA intactos, bucle del reader vacío).
  - [x] `la_bancarrota_recorta_las_deudas_a_cero` (NUEVO): mantenimiento > ingresos → dinero
    se queda en 0 (no negativo).
    → Diagrama: `juego-la_bancarrota_recorta_las_deudas_a_cero.svg` (mantenimiento 50 > 30 →
    balance −20 → clamp a 0 + ⚠️ warn de hambruna).
  - [x] `varios_fin_de_ronda_en_un_frame_cobran_varias_rondas` (NUEVO): 2 eventos en un
    frame → el balance se aplica dos veces (mantiene la simetría con el test de
    `varios_fin_de_turno_en_un_frame`).
    → Diagrama: `juego-varios_fin_de_ronda_en_un_frame_cobran_varias_rondas.svg` (×2 eventos en
    el mismo frame → balance aplicado dos veces).
  - [x] `cargo test game_systems` en verde (17 → 20 tests) y `cargo test` completo en verde.

- [x] **Fase 2 — firmada — 2026-12-08** — Diagramas** (`doc/tests/bateria-tests/`, estilo del repo, **uno por test
  modificado o creado**, nombre `juego-<nombre_del_test>.svg` con guiones bajo):
  - [x] Redibujar `juego-economia_fin_de_ronda_cobra_y_reseta_puntos.svg` (lógica por evento).
  - [x] `juego-la_economia_no_actua_sin_fin_de_ronda.svg`
  - [x] `juego-la_bancarrota_recorta_las_deudas_a_cero.svg`
  - [x] `juego-varios_fin_de_ronda_en_un_frame_cobran_varias_rondas.svg`
  - [x] Los 4 siguen la hoja de estilo común (fondo `#0f172a`, `viewBox` autoescalado, acentos
    cian/ámbar/rojo/verde) y evitan glifos tofu.
  - [x] Verificación: XML + `viewBox` + `medir-svg.py` + revisión visual en navegador.

- [x] **Fase 3 — firmada — 2026-12-08** — Documentación de tests** (`doc/tests/bateria-tests-game-systems.md`):
  - [x] Cabecera: recuento de tests del módulo y del crate (92 → 95).
  - [x] Bloque 4 («Economía de fin de ronda»): reescribir la tabla 1:1 con la lógica por evento
    (emisor → `sistema_economia_ronda`), los 4 tests y sus figuras; decidir si la bancarrota y
    el multi-evento son bloque 4 ampliado o subsección.
  - [x] «Qué NO cubre todavía»: quitar «`EventoFinRondaGlobal` sin consumidor» (la deuda 11
    está cerrada por este cambio).
  - [x] `verificar-1a1.py` en verde.

- [x] **Fase 4 — firmada — 2026-12-08** — Mapa de arquitectura** (`doc/arquitectura/readme.md` + figuras):
  - [x] Fila `sistema_economia_ronda`: nueva firma (con `MessageReader<EventoFinRondaGlobal>`),
    ✓ Update en `main.rs` (antes ✗),_tests del bloque 4.
  - [x] Fila `EventoFinRondaGlobal`: lector = `sistema_economia_ronda` (antes «nadie aún»).
  - [x] Deuda 11: marcar como **cerrada el 2026-12-08** (como la deuda 10).
  - [x] Intro y greps del pie: `main.rs` registra 9 de 11 sistemas (quedan fuera
    `dibujar_tablero_inicial`/Startup y `calcular_linea_de_tiempo`); recuento de registros
    (3 `init_resource` + 5 `add_message` + 1 `add_systems` = 9 líneas — comprobar con el grep).
  - [x] Sección 6: la cadena de avance de turno termina ahora en `sistema_economia_ronda`
    (economía + reset de PA), no «sin lector».
  - [x] Figuras: `mapa-general.svg` (EventoFinRondaGlobal ya sin marca de deuda; sistemas de
    game_systems con economia registrada), `recursos-y-mensajes.svg` (lector del evento; fila
    «nadie (lo leeria la UI)» de TesoreriaJugador → ahora también `sistema_economia_ronda`),
    `componentes-unidad-casilla.svg` si afecta. Verificación XML/medir/visual.

- [x] **Fase 5 — Verificación final** — firmada — 2026-12-08:
  - [x] `cargo test` completo en verde (95/95); `verificar-1a1.py` en verde (game_systems
    20/20); `medir-svg.py --todo` sin avisos nuevos (solo los 4 falsos positivos
    preexistentes de `conceptos/` y `gdd/`, documentados en los planes 035–037); revisión
    visual en navegador de los 6 SVG tocados (4 de tests + 2 de arquitectura) — 2026-12-08.
  - [x] `cargo run --features bevy/dynamic_linking`: arranque limpio, sin pánico (log:
    `%TEMP%\opencode\run-plan-040.log`; 12 avisos `dead_code`, 4 menos que antes porque
    `sistema_economia_ronda` ya está registrado). La traza 💰 **no es alcanzable en la app
    real todavía**: sin spawns de fichas la cola queda vacía y la guarda `is_empty()` de
    `gestionar_avance_turno` impide cerrar ronda — la lógica queda verificada en los 4 tests
    del bloque 4; se verá en consola cuando haya unidades en escena (deuda 4 del mapa) — 2026-12-08.
  - [x] GDD: los ingresos de casas (+30) son **simulados** («luego vendrán del tablero») —
    anotado en la intro del bloque 4 de la batería; GDD no tocado (los números canónicos
    viven allí y el paso histórico no se toca) — 2026-12-08.

- [x] **Fase 6 — Commit** — commit hecho — 2026-12-08 (commit único 15b5835 que cubre los planes 038-041) solo con OK explícito del humano (pendientes también los commits de
    los planes 038 y 039; decidir si se agrupan o van separados).

## Fuera de alcance

- Ingresos reales de casas desde `TableroTactico` (diseño futuro; el +30 simulado se queda).
- Registrar en `main.rs` los 2 sistemas que faltan (`dibujar_tablero_inicial`,
  `calcular_linea_de_tiempo`) — sigue siendo deuda 2/3 del mapa.
- Cambiar los números de mantenimiento/ingresos del GDD.