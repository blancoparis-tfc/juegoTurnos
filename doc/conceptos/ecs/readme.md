# ecs — cómo funciona Bevy por dentro

Aquí va la **teoría** del modelo mental que usan todos los `src/*.rs` del proyecto: qué es el `World`, qué puede tocar un sistema y qué no, y por qué Bevy obliga a ciertos rodeos. No hay reglas de diseño del juego en esta carpeta (eso está en [`doc/gdd/`](../../gdd/readme.md)) ni procedimientos paso a paso (eso está en [`doc/Parte1-Esqueleto/`](../../Parte1-Esqueleto/readme.md)).

![plano de las piezas: qué se aplica ya y qué se encola](assets/readme/mapa-ecs-bevy.svg)

## Qué hay en esta carpeta

| Página | Trata | Cuándo leerla |
|---|---|---|
| [fundamentos-ecs.md](fundamentos-ecs.md) | los 3 pilares (entidad, componente, sistema) y las piezas propias de Bevy: `World`, recursos, queries, schedules y plugins | si nunca has visto ECS o vienes de Unity/Godot |
| [comandos-diferidos.md](comandos-diferidos.md) | `Commands`: la cola de cambios estructurales, `ApplyDeferred`, el conflicto de préstamos y qué parámetros son diferidos en Bevy 0.20 | en cuanto escribas un sistema que spawnée, despawnee o toque recursos |
| [lector-y-escritor-del-mismo-mensaje.md](lector-y-escritor-del-mismo-mensaje.md) | por qué `MessageReader<M>` y `MessageWriter<M>` del mismo tipo no conviven en un sistema, y las cuatro salidas de Bevy 0.20: dos sistemas, `MessageMutator`, `commands.write_message` y `commands.queue` | cuando un sistema deba re-emitir el mensaje que está leyendo (el contraataque del 012) |
| [world-mut.md](world-mut.md) | `world_mut()`: la puerta directa y exclusiva al `World`, por qué en este repo solo se usa en los tests, y qué es un sistema exclusivo | cuando veas `app.world_mut().spawn(..)` en un test y quieras saber por qué un sistema del juego no puede hacer eso |
| [el-sprite.md](el-sprite.md) | qué es un sprite en Bevy 0.20 (el componente `Sprite`: un quad con imagen para la cámara 2D), qué vive en la entidad y qué en `Assets<Image>`, y por qué hoy el tablero se dibuja con `Mesh2d` + `ColorMaterial` | en cuanto toques `render_system.rs` o leas los pasos 040/048 de gráficos |
| [assets-y-handles.md](assets-y-handles.md) | el patrón **una malla, N colores**: los datos pesados viven en `Assets<T>`, la entidad guarda un `Handle` clonable sin copia, y el contrato de la fuente (mutar el asset lo cambia para todos sus handles) | en cuanto comparta geometría entre entidades o necesites mutar un material compartido |
| [schedules-y-cadenas.md](schedules-y-cadenas.md) | los dos schedules del repo: la cadena `.chain()` de `Startup` (escena → tablero → línea de tiempo) y por qué el `Update` puede ir suelto; el coste de calcular la cola una sola vez | al registrar sistemas nuevos, al llegar el 010 (spawn de enemigos) o al tocar el orden de `main.rs` |
| [el-centinela-imposible.md](el-centinela-imposible.md) | el valor centinela: por qué una unidad nace con `Transform::from_xyz(999.0, 999.0, 999.0)` y por qué ese valor tiene que ser imposible, no un cero | cuando veas un `Transform` centinela en los tests o te haga falta un marcador de «sin valor todavía» |
| [deteccion-de-cambios.md](deteccion-de-cambios.md) | los *change ticks* de `bevy_ecs` 0.20.1: `ComponentTicks`, `is_newer_than`, y los filtros `Changed<T>` / `Added<T>` / `Ref::is_changed` con sus salidas `set_changed` y `bypass_change_detection` | cuando uses (o te preguntes por) el `Changed<PosicionHex>` de `render_system.rs` o el previsto `Changed<Experiencia>` del 017 |
| [camara-y-espacios-de-coordenadas.md](camara-y-espacios-de-coordenadas.md) | los cuatro espacios del puntero (ventana física/lógica, viewport, mundo) y la pasarela `Camera::viewport_to_world_2d` en Bevy 0.20.1; desde el plan 041 `main.rs` sí spawnea la `Camera2d` (`configurar_escena`) | antes de implementar el picking del 006 o el zoom/paneo del 024 |
| [serializacion-serde-ron.md](serializacion-serde-ron.md) | la capa de campaña vs el estado de batalla: qué se serializa (PODs, nunca `Entity`s), RON «crudo» vs escenas de Bevy, el flujo F5/F9 sin pánico y el versionado pendiente | al implementar 015/016 o al tocar `campana_guardada.ron` |
| [hud-bevy-ui.md](hud-bevy-ui.md) | el HUD como árbol de entidades: `Node` FlexBox (no `Transform`), `Text(pub String)`, marcadores para las queries y el enlace reactivo por `is_changed()` de recursos | al implementar 019/032 o al leer el GDD 09 §HUD |

## Orden recomendado

1. [fundamentos-ecs.md](fundamentos-ecs.md) para el vocabulario.
2. [el-sprite.md](el-sprite.md) para el vocabulario del `render_system.rs` que ya está escrito: ficha ligera en el `World`, imagen pesada en `Assets`, y por qué hoy son `Mesh2d`.
3. [comandos-diferidos.md](comandos-diferidos.md) para el mecanismo que explica por qué el sistema de combate está partido en dos (`procesar_combate` escribe, `gestionar_bajas` borra) y por qué los tests necesitan `.chain()`.
4. [lector-y-escritor-del-mismo-mensaje.md](lector-y-escritor-del-mismo-mensaje.md) es su consecuencia directa: qué hacer cuando el mismo sistema necesita leer y escribir el mismo tipo de mensaje (la forma del contraataque del 012).
5. [world-mut.md](world-mut.md) es la otra cara de la moneda: si `Commands` es la puerta de dentro del schedule, `app.world_mut()` es la puerta de fuera — la que usan todos los tests para sembrar y comprobar.
6. Luego la práctica: [cadena de mensajes del combate](../sistema_combate/cadena-de-mensajes.md) y la [batería de tests de combate](../../tests/bateria-tests-combat-system.md).
7. [el-centinela-imposible.md](el-centinela-imposible.md) cuando aparezca el primer componente obligatorio al que aún no le toca un valor real: es la pareja del `Changed<T>` que ya viste en el punto 3.

## Estado del proyecto frente a esta teoría

El crate está en la raíz del repo. A fecha de 2026-12-08 `main.rs` **ya registra** los 3 recursos, los 5 mensajes y los 12 sistemas: la cadena de `Startup` (`configurar_escena → dibujar_tablero_inicial → calcular_linea_de_tiempo`) y los 9 sistemas de `Update` (en tupla suelta, sin encadenar: deuda 2 del [mapa ECS](../../arquitectura/readme.md)). La teoría de schedules, mensajes y `Commands` corre ya en la app real además de en los tests (cada test monta su `App` con `MinimalPlugins`).

## Convención de verificación

Toda afirmación sobre la API de Bevy de esta carpeta está comprobada contra la fuente de la versión fijada en `Cargo.toml` (bevy 0.20.1), en `~/.cargo/registry/src/*/bevy_ecs-0.20.1/src/`. No contra recuerdos de versiones anteriores: en Bevy los nombres cambian entre versiones (`event`→`message`, `send`→`write`, `add_event`→`add_message`).
