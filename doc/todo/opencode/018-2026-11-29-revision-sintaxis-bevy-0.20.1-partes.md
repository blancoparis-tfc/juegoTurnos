# 018 — Revisión de sintaxis Bevy de las Partes vs 0.20.1

**Fecha:** 2026-11-29 · **Modo:** revisión ya ejecutada sobre los 47 pasos; este plan queda con los **errores detectados** y **un paso por cada cambio** a aplicar en los documentos.

> Al ejecutar: copiar este archivo a `doc/todo/opencode/018-2026-11-29-revision-sintaxis-bevy-0.20.1-partes.md` (convención AGENTES.md) y marcar casillas `[x]` con firma `— AAAA-MM-DD` solo tras verificar cada cambio.

## Contexto y método

- Versión fijada: `Cargo.toml` → `bevy = "0.20.1"`; el MCP `bevy-manual` tiene indexado exactamente **0.20.1** (verificado con `bevy_index_status`, `version_source: Cargo.lock`).
- Se extrajeron todos los bloques ```rust``` de `doc/Parte1…Parte5` (≈200 KB de código) y se verificó cada símbolo Bevy contra el índice con `bevy_api`.
- El código real del repo (`src/combat_system.rs`, ~paso 003) **ya usa la API de 0.20.1** (`Message`, `MessageReader/Writer`, `add_message`): los errores están **solo en los documentos**, que mezclan API de ~0.15–0.16 con la actual.
- `doc/Parte4-arquitectura/` (037, 038) no tiene bloques de código Rust (solo toml/bash/text): **sin cambios**.

## Errores detectados (NO compatibles con Bevy 0.20.1)

### E1 — Eventos de cola: `Event` → `Message` (rebotaría al compilar)

En 0.20.1 **no existen** `EventReader`, `EventWriter`, `App::add_event` ni `EventWriter::send`. El sistema de eventos con cola se renombró a *mensajes* (ya aplicado en `src/`):

| Antes (docs, API antigua) | Ahora (0.20.1) |
|---|---|
| `#[derive(Event, Debug)]` | `#[derive(Message, Debug)]` |
| `EventReader<T>` | `MessageReader<T>` (`.read()` igual) |
| `EventWriter<T>` | `MessageWriter<T>` |
| `escritor.send(valor)` | `escritor.write(valor)` |
| `.add_event::<T>()` | `.add_message::<T>()` |

(`Event`/`#[derive(Event)]` en 0.20.1 existen pero son otra cosa: eventos de **observers** con `World::trigger`, no sirven para los `Evento*` del juego.)

Documentos afectados y ocurrencias (total: 20 archivos):

| Documento | `derive(Event)` | `EventReader` | `EventWriter` | `.send(` | `add_event` |
|---|---|---|---|---|---|
| `Parte1/001-guia-configuracion.md` | – | – | – | – | 2 |
| `Parte1/004-sistema-combate-eventos-bevy.md` (migrado a medias) | 2 | 2 | 1 | 1 | – |
| `Parte1/007-movimiento-unidades-con-raton.md` | 1 | 1 | 1 | 1 | 3 |
| `Parte1/009-Fin-de-turnos-y-ciclo-de-rondas.md` | 2 | 2 | 2 | 2 | 5 |
| `Parte1/010-colisiones-bloqueo-unidades-y-combate-contextual.md` | – | 1 | 1 | 1 | – |
| `Parte1/011-limpieza-cola-iniciativa.md` | – | 1 | 1 | 1 | – |
| `Parte1/012-sistema-contrataques.md` | 1 | 1 | 1 | 1 | – |
| `Parte1/013-Sistema-combate-distancia.md` | – | – | – | 1 | – |
| `Parte1/014-bono-terreno-ciclo-dia-noche-clima.md` | – | 2 | 1 | – | – |
| `Parte1/015-persistencia-camapaña-serde-ron.md` | 2 | 2 | 2 | 2 | 2 |
| `Parte1/017-sistema-subida-nivel-level-up.md` | 1 | – | 1 | 1 | 1 |
| `Parte1/018-desbloqueo-rasgos-por-nivel.md` | – | – | 1 | 1 | – |
| `Parte2/023-INTELIGENCIA-ARTIFICIAL-BÁSICA(IA)-enemigo.md` | – | – | 2 | 4 | – |
| `Parte2/024-CONTROL-DE-CÁMARA…md` (`MouseWheel`) | – | 1 | – | – | – |
| `Parte2/025-EFECTOS-VISUALES-DE-COMBATE.(NÚMEROS-FLOTANTES).md` | 1 | 1 | 1 (comentario) | 2 | 1 |
| `Parte2/027-CONDICIONES-DE-VICTORIA-Y-DERROTA.md` | – | – | 1 | 1 | – |
| `Parte2/029-RECLUTAMIENTO-Y-TIENDA-ENTRE-BATALLA.md` | – | – | 1 | 3 | – |
| `Parte2/031-HABILIDADES-ESPECIALES-ACTIVAS-EN.md` | – | – | 1 | 4 | – |
| `Parte3/033-EFECTOS-DE-SONIDO.md` | 1 | 1 | – | 4 | 1 |
| `Parte5/042-ANIMACIÓN-DE-DESPLAZAMIENTO-SUAVE.md` | – | – | 1 | 1 | – |

### E2 — `despawn_recursive()` eliminado — `Parte2/028`

En 0.20.1 no existe `EntityCommands::despawn_recursive`. `despawn()` ya despawn recursivamente a los hijos (`Children` es `RelationshipTarget` que se despawna con el padre). El paso 028 usa `commands.entity(ent).despawn_recursive();` y un comentario que lo explica.

### E3 — `OrthographicProjection` como componente — `Parte5/047`

En 0.20.1 el componente de la cámara es el enum `Projection` (`bevy::camera::Projection`); `OrthographicProjection` es solo su variante interna y **no es componente**. El paso 047 declara `Query<(&Transform, &OrthographicProjection), With<Camera2d>>`. El paso 024 ya lo hace bien (`Query<&mut Projection, With<Camera2d>>` + `let Projection::Orthographic(ref mut ortho) = *projection`) — 047 debe alinearse con 024.

### A1 — Aviso (compila pero deprecado) — `Parte5/046`

`Interaction` en 0.20.1 es un alias **deprecado** (`DeprecatedInteraction`). Sigue funcionando, pero lo moderno es *picking*: mensajes `PointerClick` / `PointerOver` (con `MessageReader`) y componentes de estado como `bevy::ui::interaction_states::Pressed`. `RelativeCursorPosition` **sí sigue vigente** (campos `normalized`/`cursor_over`). Paso opcional.

## APIs verificadas como VÁLIDAS en 0.20.1 (no tocar)

`Camera2d` + `commands.spawn(Camera2d)` (auto-`Projection`) · `Projection::Orthographic`/`ortho.scale` (024) · `viewport_to_world_2d(&GlobalTransform, Vec2) -> Result` · `Mesh2d`/`MeshMaterial2d`/`ColorMaterial`/`RegularPolygon`/`Annulus`/`Circle`/`Rectangle` · `Sprite`/`TextureAtlas`/`TextureAtlasLayout::from_grid(tile, cols, rows, padding, offset)` · `ImagePlugin::default_nearest()` · audio 0.20 (`AudioPlayer::new`, `PlaybackSettings::{DESPAWN, LOOP, with_volume}`, `Query<&AudioSink>` con `set_volume/volume/is_muted/toggle_mute`, `Volume::Linear`, `Handle<AudioSource>`) · `ButtonInput`/`just_pressed`/`pressed`/`MouseWheel`/`MouseScrollUnit`/`Window::cursor_position` · `States`/`init_state`/`in_state`/`NextState::set`/`OnEnter`/`OnExit` · `run_if`/`.chain()` · `Query::single/single_mut` (devuelven `Result`, el `if let Ok(…)` de los docs es correcto) · `with_children`/`RemovedComponents`/`Timer::from_seconds`/`just_finished`/`Time::delta(_secs)` · `Val`/`Node`/`UiRect`/`BorderRadius::all`/`BackgroundColor`/`BorderColor`/`PositionType`/`Text`/`TextFont`/`TextColor`/`Text2d` · `Color::srgb/srgba/darker/with_alpha` · `WindowPlugin.primary_window` + `Window::resolution`.

## Pasos (uno por cambio)

### Parte 1 — Eventos → Mensajes

- [x] **P1.** `doc/Parte1-Esqueleto/001-guia-configuracion.md`: en el `main.rs` de ejemplo, `.add_event::<EventoAtaque>()` y `.add_event::<EventoUnidadEliminada>()` → `.add_message::<…>()` (2). — 2026-11-29
- [x] **P2.** `doc/Parte1-Esqueleto/004-sistema-combate-eventos-bevy.md`: unificar al API Message que ya aparece en parte del doc — quedan 2 `#[derive(Event, Debug)]` → `#[derive(Message, Debug)]`, 2 `EventReader` → `MessageReader`, 1 `EventWriter` → `MessageWriter`, 1 `.send(` → `.write(`; dejar intactos los bloques Message/`add_message` ya correctos. — 2026-11-29
- [x] **P3.** `doc/Parte1-Esqueleto/007-movimiento-unidades-con-raton.md`: 1 derive, 1 `EventReader`, 1 `EventWriter`, 1 `.send(`, 3 `add_event` → API Message. — 2026-11-29
- [x] **P4.** `doc/Parte1-Esqueleto/009-Fin-de-turnos-y-ciclo-de-rondas.md`: 2 derive, 2 `EventReader`, 2 `EventWriter`, 2 `.send(`, 5 `add_event` → API Message. — 2026-11-29
- [x] **P5.** `doc/Parte1-Esqueleto/010-colisiones-bloqueo-unidades-y-combate-contextual.md`: 1 `EventReader`, 1 `EventWriter`, 1 `.send(` → Message. — 2026-11-29
- [x] **P6.** `doc/Parte1-Esqueleto/011-limpieza-cola-iniciativa.md`: 1 `EventReader`, 1 `EventWriter`, 1 `.send(` → Message. — 2026-11-29
- [x] **P7.** `doc/Parte1-Esqueleto/012-sistema-contrataques.md`: 1 derive, 1 `EventReader`, 1 `EventWriter`, 1 `.send(` → Message. — 2026-11-29
- [x] **P8.** `doc/Parte1-Esqueleto/013-Sistema-combate-distancia.md`: 1 `eventos_ataque.send(EventoAtaque {…})` → `.write(…)`. — 2026-11-29
- [x] **P9.** `doc/Parte1-Esqueleto/014-bono-terreno-ciclo-dia-noche-clima.md`: 2 `EventReader`, 1 `EventWriter` → Message. — 2026-11-29
- [x] **P10.** `doc/Parte1-Esqueleto/015-persistencia-camapaña-serde-ron.md`: 2 derive, 2 `EventReader`, 2 `EventWriter`, 2 `.send(`, 2 `add_event` (`EventoGuardarCampana`/`EventoCargarCampana`) → Message. — 2026-11-29
- [x] **P11.** `doc/Parte1-Esqueleto/017-sistema-subida-nivel-level-up.md`: 1 derive, 1 `EventWriter`, 1 `.send(`, 1 `add_event::<EventoSubidaNivel>` → Message. — 2026-11-29
- [x] **P12.** `doc/Parte1-Esqueleto/018-desbloqueo-rasgos-por-nivel.md`: 1 `EventWriter`, 1 `.send(` → Message. — 2026-11-29

### Parte 2 — Motor IA

- [x] **P13.** `doc/Parte2-motor-ia/023-INTELIGENCIA-ARTIFICIAL-BÁSICA(IA)-enemigo.md`: 2 `EventWriter` (`ev_ataque`, `ev_fin_turno`), 4 `.send(` → Message. — 2026-11-29
- [x] **P14.** `doc/Parte2-motor-ia/024-CONTROL-DE-CÁMARA-(ZOOM-Y-DESPLAZAMIENTO).md`: `EventReader<MouseWheel>` → `MessageReader<MouseWheel>` (único punto; el resto del doc ya usa `Projection` correctamente). — 2026-11-29
- [x] **P15.** `doc/Parte2-motor-ia/025-EFECTOS-VISUALES-DE-COMBATE.(NÚMEROS-FLOTANTES).md`: 1 derive `EventoTextoFlotante`, 1 `EventReader`, 1 `EventWriter` (en comentario), 2 `.send(`, 1 `add_event` → Message. — 2026-11-29
- [x] **P16.** `doc/Parte2-motor-ia/027-CONDICIONES-DE-VICTORIA-Y-DERROTA.md`: 1 `EventWriter<EventoGuardarCampana>`, 1 `.send(` → Message. — 2026-11-29
- [x] **P17.** `doc/Parte2-motor-ia/028-REINICIO-AUTOMÁTICO-DE-MAPA.md`: `commands.entity(ent).despawn_recursive();` → `commands.entity(ent).despawn();` y actualizar el comentario «despawn_recursive() elimina también las barras de vida hijas» → «`despawn()` elimina también los hijos (`Children`) recursivamente». — 2026-11-29
- [x] **P18.** `doc/Parte2-motor-ia/029-RECLUTAMIENTO-Y-TIENDA-ENTRE-BATALLA.md`: 1 `EventWriter<EventoGuardarCampana>`, 3 `.send(` → Message. — 2026-11-29
- [x] **P19.** `doc/Parte2-motor-ia/031-HABILIDADES-ESPECIALES-ACTIVAS-EN.md`: 1 `EventWriter<EventoTextoFlotante>`, 4 `.send(` → Message. — 2026-11-29

### Parte 3 — Música

- [x] **P20.** `doc/Parte3-musica/033-EFECTOS-DE-SONIDO.md`: 1 derive `EventoSonido`, 1 `EventReader`, 1 `add_event::<EventoSonido>`, 4 `.send(` → Message. (El audio de 034–036 ya es válido en 0.20.1: no tocar.) — 2026-11-29

### Parte 5 — Imágenes

- [x] **P21.** `doc/Parte5-imagines/042-ANIMACIÓN-DE-DESPLAZAMIENTO-SUAVE.md`: 1 `EventWriter<EventoSonido>`, 1 `.send(EventoSonido(TipoSonido::Paso))` → Message. — 2026-11-29
- [x] **P22.** `doc/Parte5-imagines/047-RECTÁNGULO-DE-ENCUADRE-EN-EL-MINIMA.md`: cambiar `q_camara: Query<(&Transform, &OrthographicProjection), With<Camera2d>>` por `Query<(&Transform, &Projection), With<Camera2d>>` y extraer la escala con `let Projection::Orthographic(ortho) = *projection else { return; };` (mismo patrón que el paso 024). — 2026-11-29

### Opcional (deprecado, no error)

- [ ] **P23.** `doc/Parte5-imagines/046-CLIC-EN-EL-MINIMAPA-PARA-CENTRAR-CAMARA.md`: sustituir `Interaction` (alias deprecado `DeprecatedInteraction`) por el patrón de picking 0.20.1 — `MessageReader<PointerClick>` (observer/sistema sobre `ContenedorMinimapa`) manteniendo `RelativeCursorPosition::normalized` (sigue vigente). Añadir nota al margen de que la API antigua compila con deprecation warning. — 2026-11-29: APLAZADA (se añadió al doc la nota de deprecación de `Interaction` y la vía moderna de picking; el código del paso sigue con la API deprecada que aún compila) → se ejecuta en el plan 019 (`doc/todo/opencode/019-2026-11-29-minimapa-clic-picking.md`)

### Verificación final

- [x] **P24.** Re-escaneo: repetir la extracción de bloques ```rust``` de las 5 Partes y comprobar **0 coincidencias** de `EventWriter|EventReader|add_event|derive(Event|\.send\(|despawn_recursive|&OrthographicProjection` (y, si P23 hecho, 0 de `Interaction::`). — 2026-11-29
- [x] **P25.** Confirmar que `src/` sigue compilando y que su API Message coincide con la de los docs corregidos: `cargo run --features bevy/dynamic_linking` (o `cargo check`), más `cargo test`. — 2026-11-29

## Notas

- Grep rápido por archivo durante la ejecución: `rg -n "EventWriter|EventReader|add_event|derive\(Event,|\.send\(" doc/ParteX/NNN-*.md`.
- Los `.send(` están siempre sobre variables de tipo writer (`eventos_*`, `ev_*`); cada conversión debe dejar el tipo declarado en `MessageWriter` para que el fragmento sea autoconsistente.
- No renombrar las structs `Evento*` del juego ni su prosa en español: solo la mecánica Bevy (Message). Si algún texto explicativo dice «evento de Bevy», ajustarlo a «mensaje» para no contradecir el código.
- Este plan solo toca `doc/`; no cambia `src/` (ya migrado).

## Registro de ejecución — 2026-11-29
- P1–P21: renombrado automatizado con recuento verificado (`derive(Message`, `MessageReader/Writer`, `add_message`, `.write(`); también se migraron las menciones en prosa de los docs.
- P17 (028) y P22 (047): ediciones manuales; 047 usa ahora `Query<&Projection>` + `let Projection::Orthographic(proyeccion) = proyeccion else` igual que 024.
- Extra: corregida también la referencia obsoleta a `despawn_recursive()` en `doc/gdd/08-victoria.md`.
- P24: re-escaneo `rg` sobre doc/Parte* → 0 coincidencias de `EventWriter|EventReader|add_event|derive(Event|.send(|despawn_recursive|&OrthographicProjection`. (Los docs de `conceptos/` mencionan los nombres antiguos solo a propósito, como comparación antes/ahora.)
- P25: `cargo check` termina sin errores (27 avisos dead-code esperados); `cargo test` → 42 passed, 0 failed.