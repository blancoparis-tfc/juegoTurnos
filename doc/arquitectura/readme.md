# Mapa de arquitectura ECS — componentes, recursos y mensajes

> **Fotografía del código tomada el 2026-12-06** (WIP del paso 007 + plan 033: 79 tests en verde,
> picking reescrito sobre `EventoOrdenMovimiento`, avisos `unused` limpiados). La fuente de verdad
> es `src/`: este documento la describe con `archivo:línea`, y
> [AGENTES.md → «Mapa de arquitectura ECS»](../../AGENTES.md) obliga a actualizarlo **en el mismo
> commit** de cualquier cambio que lo afecte. Al final tienes el comando grep para comprobar que
> el mapa sigue fresco.

Aquí vive **todo lo que Bevy registra o podría registrar**: componentes, recursos, mensajes, los
sistemas que los leen/escriben y las relaciones entre ellos. No es teoría (eso está en
[`doc/conceptos/ecs/`](../conceptos/ecs/readme.md)) ni reglas de juego (eso está en el
[GDD](../gdd/readme.md)): es el inventario del crate.

![Mapa general de la arquitectura ECS](assets/readme/mapa-general.svg)

El mapa general se lee por forma (rectángulo = componente, píldora = recurso, óvalo azul =
mensaje, rombo = tipo puro) y por color de arista (verde sólido = la usa hoy; discontinua = la
traerá el paso indicado). El WIP del paso 007 ya conectó buena parte del grafo: **`main.rs`
registra 5 de los 8 sistemas, 3 de los 4 recursos propios y los 3 mensajes** — lo que falta, y
algún fallo que eso arrastra, está listado en la sección 7.

---

## 1. Sistemas (los nodos del grafo)

| Sistema | Archivo:línea | Etapa objetivo | Parametros (firma real) | ¿Registrado en `main.rs`? | Tests |
|---|---|---|---|---|---|
| `dibujar_tablero_inicial` | `render_system.rs:48` | `Startup` | `Commands`, `ResMut<Assets<Mesh>>`, `ResMut<Assets<ColorMaterial>>`, `ResMut<TableroTactico>` (el 007 rellena `casillas` en la línea 87) | ✗ (debería ir en `Startup`: ver deuda 3) | [batería de render](../tests/bateria-tests-render-system.md) bloque 1 (6) |
| `sincronizar_visuales_unidades` | `render_system.rs:120` | `Update` | `Query<(&PosicionHex, &mut Transform), (With<Unidad>, Changed<PosicionHex>)>` | ✓ Update | batería de render bloque 2 (4) |
| `detectar_clic_tablero` | `render_system.rs:154` | `Update`, **tras `TransformSystems::Propagate`** | `Res<ButtonInput<MouseButton>>`, `Query<&Window, With<PrimaryWindow>>`, `Query<(&Camera, &GlobalTransform)>`, `MessageWriter<EventoOrdenMovimiento>` (desde el 007; antes `ResMut<CasillaBajoCursor>`) | ✓ Update (sin orden explícito: ver deuda 2) | batería de render bloque 3 (8, espía `OrdenesCapturadas`) |
| `calcular_linea_de_tiempo` | `game_systems.rs:76` | `Update`, **antes que `sistema_movimiento_tactico`** | `Query<(Entity, &Estadisticas), With<Unidad>>`, `ResMut<ColaIniciativa>` | ✗ | [batería de `game_systems`](../tests/bateria-tests-game-systems.md) bloque 1 (1) |
| `sistema_movimiento_tactico` | `game_systems.rs:110` | `Update` | `MessageReader<EventoOrdenMovimiento>`, `Query<(&mut PosicionHex, &mut PuntosAccion), With<Unidad>>`, `Res<ColaIniciativa>`, `Res<TableroTactico>` | ✓ Update | batería de `game_systems` bloques 2-3 (8) |
| `sistema_economia_ronda` | `game_systems.rs:161` | `Update` (fin de ronda) | `Query<&EconomiaUnidad, With<Unidad>>`, `ResMut<TesoreriaJugador>`, `Query<&mut PuntosAccion, With<Unidad>>` | ✗ | batería de `game_systems` bloque 4 (1) |
| `procesar_combate` | `combat_system.rs:90` | `Update`, **antes que `gestionar_bajas`** | `MessageReader<EventoAtaque>`, `MessageWriter<EventoUnidadEliminada>`, `Query<(&PosicionHex, &PerfilCombate, &Elevacion), With<Unidad>>`, `Query<(&mut Estadisticas, &mut Experiencia), With<Unidad>>` | ✓ Update (sin encadenar: ver deuda 3) | [batería de combate](../tests/bateria-tests-combat-system.md) (20) |
| `gestionar_bajas` | `combat_system.rs:226` | `Update` | `MessageReader<EventoUnidadEliminada>` + `Query`/`Commands` para despawn | ✓ Update (sin encadenar: ver deuda 3) | batería de combate bloque 4 (1) |

## 2. Componentes (`#[derive(Component)]`)

| Componente | Archivo:línea | Quien lo escribe | Quien lo lee | Tests |
|---|---|---|---|---|
| `Unidad` (marcador) | `game_systems.rs:9` | solo spawns (tests) | filtro `With<Unidad>` en los 5 sistemas de lógica y render | [batería de `game_systems`](../tests/bateria-tests-game-systems.md) |
| `PosicionHex` | `game_systems.rs:12` | `sistema_movimiento_tactico` (unico) | `procesar_combate` (distancias/flanco), `sincronizar_visuales_unidades` (espejo) | baterías de `game_systems` y combate |
| `Estadisticas` | `game_systems.rs:16` | `procesar_combate` (dano) | `calcular_linea_de_tiempo` (velocidad) | baterías de combate y `game_systems` |
| `PuntosAccion` | `game_systems.rs:24` | `sistema_movimiento_tactico` (gasta 1), `sistema_economia_ronda` (recarga) | — | batería de `game_systems` |
| `EconomiaUnidad` | `game_systems.rs:31` | — (lo fija el spawn) | `sistema_economia_ronda` (mantenimiento) | batería de `game_systems` |
| `EstadoGuardia` | `game_systems.rs:37` | nadie | **nadie aun** (lo pedira la guardia activa, doc 013) | — (deuda 7) |
| `PerfilCombate` | `combat_system.rs:25` | — (lo fija el spawn) | `procesar_combate` (triangulo de rasgos) | [bateria de combate](../tests/bateria-tests-combat-system.md) |
| `Experiencia` | `combat_system.rs:35` | `procesar_combate` (xp por last-hit) | — | bateria de combate |
| `Elevacion` (enum Component) | `combat_system.rs:44` | — (lo fija el spawn) | `procesar_combate` (bono de altura) | bateria de combate |
| `CasillaVisual` (marcador) | `render_system.rs:23` | `dibujar_tablero_inicial` (spawn) | tests del bloque 1 | [bateria de render](../tests/bateria-tests-render-system.md) |

Tipos puros del combate sin `Component`: `RasgoCombate` (`combat_system.rs:15`, valor dentro de
`PerfilCombate.rasgos`) y los dos `Message` de la sección 4.

![Componentes por entidad](assets/readme/componentes-unidad-casilla.svg)

## 3. Recursos (`#[derive(Resource)]`)

| Recurso | Archivo:línea | Quien lo escribe | Quien lo lee | Tests |
|---|---|---|---|---|
| `TesoreriaJugador` | `game_systems.rs:46` | `sistema_economia_ronda` | nadie aun (la UI del doc 042) | [batería de `game_systems`](../tests/bateria-tests-game-systems.md) bloque 4 |
| `ColaIniciativa` | `game_systems.rs:52` | `calcular_linea_de_tiempo` | `sistema_movimiento_tactico` | batería de `game_systems` bloques 1-3 |
| `TableroTactico` | `game_systems.rs:59` | `dibujar_tablero_inicial` (inserta los 9 hex con su `TipoTerreno`, `render_system.rs:87`) — pero el sistema no está en `Startup`, así que en la app real queda vacío | `sistema_movimiento_tactico` (límites del mapa) | assert del relleno: `dibujar_tablero_rellena_el_mapa_logico` ([render bloque 1](../tests/bateria-tests-render-system.md)); clave `HexCoord`: [hex_grid bloque 5](../tests/bateria-tests-hex-grid.md) |
| `CasillaBajoCursor` | `render_system.rs:33` | **nadie**: `detectar_clic_tablero` dejó de escribirlo con el 007 (ahora emite `EventoOrdenMovimiento`) | nadie aun | — (los 8 tests de picking se reescribieron el 2026-12-05 sobre el mensaje; el recurso queda muerto: deuda 8) |

## 4. Mensajes (`#[derive(Message)]`) — correo entre sistemas

![Recursos globales y mensajes](assets/readme/recursos-y-mensajes.svg)

| Mensaje | Archivo:línea | Emisores | Lectores | Estado |
|---|---|---|---|---|
| `EventoOrdenMovimiento` | `game_systems.rs:64` | `detectar_clic_tablero` (registrado en `main.rs`; la app aún no tiene cámara, deuda 4) | `sistema_movimiento_tactico` | cadena completa en tests ([render bloque 3](../tests/bateria-tests-render-system.md) + [batería de `game_systems`](../tests/bateria-tests-game-systems.md)) |
| `EventoAtaque` | `combat_system.rs:66` | nadie en la app (lo lanzara la resolucion de turno, doc 010) | `procesar_combate` | cadena completa en tests |
| `EventoUnidadEliminada` | `combat_system.rs:75` | `procesar_combate` (`MessageWriter`) | `gestionar_bajas` | cadena completa en tests |

En los tests los mensajes se registran con `add_message::<M>()` y se emiten desde sistemas
gatillo (ver `gatillo_ataque` en la bateria de combate y `emisor_orden` en `game_systems::tests`).

## 5. Bevy 0.20.1 prestado que usamos

| Tipo de Bevy | Donde lo toca el proyecto | Para que |
|---|---|---|
| `Window` + `PrimaryWindow` | `main.rs:23` (ventana 1280×720); `detectar_clic_tablero` | origen del pixel de clic; `set_cursor_position` en tests |
| `ButtonInput<MouseButton>` | `detectar_clic_tablero` | `just_pressed(MouseButton::Left)` |
| `Camera` / `Camera2d` / `GlobalTransform` | `detectar_clic_tablero` (`viewport_to_world_2d`) | conversión ventana → mundo; **la app aun no tiene camara** (doc 024) |
| `Transform` / `GlobalTransform` | `sincronizar_visuales_unidades`, `dibujar_tablero_inicial` | copia en pantalla de la logica; el picking debe ir tras `TransformSystems::Propagate` |
| `Mesh2d` / `MeshMaterial2d<ColorMaterial>` / `Assets<Mesh>` / `Assets<ColorMaterial>` | `dibujar_tablero_inicial` | pintar casillas; los hexagonos salen de `a_pixel` |
| `Message` / `MessageReader` / `MessageWriter` / `add_message` | `game_systems`, `combat_system` | el correo de las secciones anteriores |
| `Res` / `ResMut` / `Query` / `With` / `Changed` / `Commands` | todos los sistemas | el andamiaje ECS habitual |

## 6. Relaciones: como fluye un frame

![Flujo del picking: clic, camara, CasillaBajoCursor y la futura orden de movimiento](assets/readme/flujo-picking.svg)

![Flujo de combate: la cadena EventoAtaque → procesar_combate → EventoUnidadEliminada → gestionar_bajas](assets/readme/flujo-combate.svg)

- **Bundle de la ficha** (hoy una convencion de spawns, no un tipo `Bundle`): `Unidad +
  PosicionHex + Estadisticas + PuntosAccion + EconomiaUnidad + EstadoGuardia`, y en combate
  `PerfilCombate + Elevacion + Experiencia`. El `Bundle` explicito llega con el doc 021.
- **Bundle de la casilla**: `CasillaVisual + Mesh2d + MeshMaterial2d<ColorMaterial> + Transform`.
  La casilla **no** lleva `PosicionHex`: la posicion logica es de la ficha; el `Transform` de la
  casilla es la proyeccion de `a_pixel`.
- **Cadena del turno objetivo (ya montada a falta de cámara y fichas)**: clic →
  `detectar_clic_tablero` (pixel → `desde_pixel`) → `EventoOrdenMovimiento` →
  `sistema_movimiento_tactico` (valida `TableroTactico`, PA y turno en `ColaIniciativa`) →
  `PosicionHex` (`Changed`) → `sincronizar_visuales_unidades` → `Transform`. El eslabón
  `CasillaBajoCursor` quedó fuera de la cadena con el 007 (deuda 8).
- **Cadena de combate**: `EventoAtaque` → `procesar_combate` → daanio en `Estadisticas` + XP en
  `Experiencia` → si la vida llega a 0, `EventoUnidadEliminada` → `gestionar_bajas` (despawn y
  fuera de `ColaIniciativa`).
- **Orden que importa**: `calcular_linea_de_tiempo` antes que `sistema_movimiento_tactico`
  (regla de `AGENTES.md`); `procesar_combate` antes que `gestionar_bajas` (el mensaje se escribe
  y se lee en el mismo frame); el picking tras `TransformSystems::Propagate`.

## 7. Deuda visible (lo que el mapa muestra en rojo o en discontinuo)

1. ~~**El relleno de `TableroTactico` no está assertionado**~~ — **cerrada el 2026-12-06** (plan 033):
   el test `dibujar_tablero_rellena_el_mapa_logico` verifica las 9 claves, `(0,1) → Montana` y las
   8 llanuras tras el Startup ([batería de render](../tests/bateria-tests-render-system.md), bloque 1).
2. **Orden de sistemas no fijado**: los cinco registrados van en una tupla suelta de `Update`,
   sin `.chain()` ni `before/after`. `AGENTES.md` exige `calcular_linea_de_tiempo` antes que
   `sistema_movimiento_tactico`, y el picking debe ir **tras `TransformSystems::Propagate`**.
3. **Faltan tres registros**: `dibujar_tablero_inicial` (debería ir en `Startup`),
   `calcular_linea_de_tiempo` (sin él `ColaIniciativa` queda vacía y el movimiento sale por
   `return` en el primer evento) y `sistema_economia_ronda`.
4. **No hay cámara en la app** (doc 024): sin `Camera`, `q_camara.single()` falla y el picking
   queda silenciosamente sin efecto aunque todo lo demás esté bien. Tampoco hay ninguna unidad
   en escena: nadie hace `spawn` de fichas fuera de los tests.
5. ~~**El tramo clic → orden no tiene tests**~~ — **cerrada el 2026-12-06** (plan 033): los 8
   tests de picking se reescribieron sobre el mensaje `EventoOrdenMovimiento` con el espía
   `OrdenesCapturadas` y ventana/cámara de mentira headless ([batería de render](../tests/bateria-tests-render-system.md),
   bloque 3). Lo que sigue sin verificar es la emisión en la **app real** (deuda 4: sin cámara).
6. `TableroTactico` lo rellena `dibujar_tablero_inicial` (`render_system.rs:87`), pero ese
   sistema **no está registrado en `Startup`**: en la app real el mapa queda vacío y todo clic
   cae en «fuera del tablero».
7. `EstadoGuardia` no lo usa ningún sistema (doc 013).
8. **`CasillaBajoCursor` es código muerto**: tras el 007 nadie lo escribe ni lo lee. O lo
   consume la previsualización de rango (docs 008/013) o se borra; el mapa lo marca gris.
9. Dos cámaras → `detectar_clic_tablero` sale por `Err`: deuda que el minimapa (doc 044)
   convertirá en bug. El comportamiento **sí tiene test desde el 2026-12-06**:
   `dos_camaras_no_emite_orden` (bloque 3 de la batería de render) lo fija sobre el mensaje.
10. ~~**Avisos `unused` del WIP del 007**~~ — **cerrada el 2026-12-06** (plan 033): limpiados los
    tres (`TipoTerreno` en `combat_system.rs:2`, `transform` en `render_system.rs:9`, `pos_atk` →
    `_pos_atk` en `combat_system.rs:104`); `cargo check` ya no emite ningún `unused`. Quedan los
    avisos `dead_code` legítimos (deudas 7 y 8 y variantes sin usar).

## Como comprobar que este mapa sigue fresco

Desde la raiz del repo (los numeros de linea de las tablas deben coincidir con estos greps):

```powershell
# recuento por categoria: 17 propias (10 Component + 4 Resource + 3 Message)
# + 5 andamios de test (OrdenPrueba y MuertesDetectadas en combat_system,
#   OrdenPendiente y OrdenesPendientes en game_systems, OrdenesCapturadas en
#   render_system) = 22 lineas
Select-String -Path src\*.rs -Pattern "derive\((Component|Resource|Message)"
# debe listar las 7 lineas de registro de main.rs (3 init_resource + 3 add_message
# + 1 add_systems con los 5 sistemas) y cuadrar con la columna
# «Registrado en main.rs» de la seccion 1
Select-String -Path src\main.rs -Pattern "add_systems|add_message|init_resource"
```

Si `main.rs` gana o pierde un `add_systems`, o nace/muere un `derive(Component|Resource|Message)`,
o cambia la firma de un sistema, actualiza la tabla afectada y la figura correspondiente en el
mismo commit (regla en `AGENTES.md`).
