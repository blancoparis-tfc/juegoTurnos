# Serializar la campaña: serde, RON y lo que a propósito NO se guarda

> Concepto (pasos [015](../../Parte1-Esqueleto/015-persistencia-camapaña-serde-ron.md) y [016](../../Parte1-Esqueleto/016-despliegue-desde-la-reserva-de-veteranos.md)). Explica la división **campaña ≠ estado de batalla**, por qué lo que viaja a disco es una *proyección* de PODs y no el `World`, qué aporta RON frente a las escenas de Bevy, el flujo F5/F9 con sus errores sin pánico, y el problema abierto del **versionado** del guardado. Las cifras del guardado (contenido de `VeteranoGuardado`, fatiga, escuadra inicial) son propiedad del [GDD 04 §Campaña persistente](../../gdd/04-progresion.md).
>
> **Estado honesto:** las dependencias `serde` (feature `derive`) y `ron 0.8` ya están en `Cargo.toml` (✅ en GDD 04), pero `src/save_system.rs` **no existe todavía** y ningún tipo del código tiene derives de serde — `RasgoCombate` (`src/combat_system.rs:14`) aún no tiene `Serialize/Deserialize`, el paso 015 lo pide explícitamente. Esta página describe el diseño cerrado del paso, no código vivo.

## 1. Dos capas: lo que sobrevive a un reinicio y lo que no

El diseño no guarda «la partida»: guarda **la campaña**. Son dos capas con ciclos de vida distintos:

| | Capa de batalla (en el `World`) | Capa de campaña (en disco) |
|---|---|---|
| Qué es | entidades con `PosicionHex`, `ColaIniciativa`, PA, enemigos, terreno, `Transform` | recurso `DatosCampana`: nivel de mapa, tesorería y `reserva_veteranos: Vec<VeteranoGuardado>` |
| Ciclo | muere al terminar la batalla o al reiniciar el proceso | sobrevive entre batallas y entre ejecuciones del juego |
| Vuelve | **reconstruida** por `desplegar_desde_reserva` (016) | **leída** tal cual desde `campana_guardada.ron` |

![qué capa sobrevive al reinicio y cuál se reconstruye](assets/serializacion-serde-ron/capa-campana-vs-batalla.svg)

Que la batalla no se serialice no es una pereza: es la única forma sana en ECS.

- **El `World` no es serializable como un todo.** Un `World` es un grafo de archivos de componentes con *entity refs* — y un `Entity` es solo `(índice, generación)` (`bevy_ecs-0.20.1/src/entity/mod.rs:424-431`): esos números no significan nada en un proceso nuevo, las generaciones se reinician. Cualquier save que guardara `Entity`s sería basura en el siguiente arranque. Por eso el diseño **no persiste referencias**: `VeteranoGuardado` es un registro plano sin ninguna `Entity` dentro (campos en GDD 04 §Campaña persistente).
- **La batalla es reconstruible.** Con la campaña + el `nivel_mapa_actual` (que semilla el mapa procedural, GDD 01/08) el despliegue de 016 regenera una batalla completa: casillas de despliegue fijas, enemigos del escenario, y la línea de tiempo recalculada con la cadena `.chain()` de Startup (escena → tablero → desplegar → `calcular_linea_de_tiempo`) para que la iniciativa nazca ya con los datos cargados — si no, la cola se calcularía con velocidad de relleno.
- **Guardar el medio turno sería frágil.** Un guardado a mitad de batalla exigiría serializar también el orden de iniciativa, los PA gastados y los efectos pendientes; 015/016 eligen el punto único de verdad: la reserva entre batallas. (El guardado automático lo dispara la **victoria**, GDD 08; no hay autosave táctico.)

## 2. La proyección: serde sobre PODs, no sobre el World

El patrón de 015 son tres derives sobre estructuras **planas**, deliberadamente separadas de los componentes:

```rust
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VeteranoGuardado { nombre, es_heroe, vida…, xp, nivel, fatiga } // campos: GDD 04

#[derive(Resource, Serialize, Deserialize, Debug, Clone, Default)]
pub struct DatosCampana { nivel_mapa_actual, oro_tesoreria, reserva_veteranos }
```

- `VeteranoGuardado` **no es componente ni `Message`**: es un POD. Al guardar, el sistema consulta las unidades supervivientes del jugador (solo `bando_jugador == true`, GDD 04) y copia campo a campo los `Component`s en el registro; al cargar, es `desplegar_desde_reserva` quien convierte cada registro en entidades nuevas. La serialización nunca toca una entidad: por eso puede fallar sin dejar el `World` a medias.
- `DatosCampana` es la única excepción doble (`Resource + Serialize + Deserialize`): un recurso que *es* el documento. Funciona porque todo su interior es POD; meter ahí un `Entity` o un `Handle` rompería el round-trip en silencio conceptual (un `Handle` apunta a `Assets` de este proceso).
- `RasgoCombate` (enum) necesita también sus derives porque `Vec<RasgoCombate>` vive dentro del save — es el único `#[derive]` que 015 añade a un tipo que **sí** es parte del juego (`combat_system.rs`).

## 3. Por qué RON «crudo», y no las escenas de Bevy

Bevy ya usa RON para sus *scenes* (`.ron` de `bevy_scene`, vía `Reflect`)… pero 015 escribe y lee el archivo a mano con `fs::write` / `fs::read_to_string` + `ron::from_str`. La comparación:

| | Escenas de Bevy (`DynamicScene`) | Guardado de 015 (`serde` + `ron`) |
|---|---|---|
| Qué serializa | entidades y componentes con `Reflect` | una struct POD que uno define |
| Coste | `#[reflect(…)]` en cada componente, registro de tipos | dos derives en tres tipos |
| Formato | orientado a escena (spawn de entidades) | orientado a datos (el archivo **es** `DatosCampana`) |
| Control de errores | asset server, hot-reload | `match` explícito, sin pánico |

Para un save de campaña, la segunda columna es más corta y más legible: el archivo es literalmente la forma de `DatosCampana` (ejemplo real generado, al final del doc 015). El RON además escribe enums de Rust «pelados» (`rasgos: [InfanteriaLigera]`), que es lo que un humano quiere editar a mano si hace falta.

Detalle verificado del proyecto: en `Cargo.lock` conviven **dos `ron`** — el nuestro, 0.8.1, dependiente directo de `hex_tactics`, y el 0.12.3 que arrastra `bevy_asset`/`bevy_animation` (`cargo tree -i ron`). Son crates distintos enlazados en el mismo binario: el guardado **no pasa** por el pipeline de assets de Bevy y las scenes no usan nuestro `ron 0.8`. No hay conflicto, pero tampoco hay que «unificarlos» creyendo que son el mismo mecanismo.

Un detalle terreno del diseño: `const RUTA_GUARDADA: &str = "campana_guardada.ron"` es **ruta relativa al directorio de trabajo**, no al ejecutable. En desarrollo (cargo desde la raíz) cae en la raíz del repo; desplegado (038), donde el usuario lance el exe. Es aceptable para el alcance del juego, pero conviene saberlo antes de escribir cualquier prueba que lea el archivo.

## 4. El flujo F5/F9: teclas que emiten eventos, errores que no revientan

![flujo de guardado y carga: teclas, sistemas, disco, y las dos ramas de error](assets/serializacion-serde-ron/flujo-f5-f9.svg)

La entrada sigue el patrón de [cadena-de-mensajes.md](../sistema_combate/cadena-de-mensajes.md): el sistema de teclado **solo emite** `EventoGuardarCampana` / `EventoCargarCampana` al detectar `just_pressed(KeyCode::F5)` / `just_pressed(KeyCode::F9)`; los sistemas de guardado/carga resuelven. (API verificada en la fuente: `KeyCode::F5` en `bevy_input-0.20.1/src/keyboard.rs:663`, `ButtonInput::just_pressed` en `src/button_input.rs:188`.) La cadena queda:

1. **Guardar:** leer el `World` (query de supervivientes del jugador) → reconstruir `reserva_veteranos` → mutar `DatosCampana` (con la fatiga que fija GDD 04 §Fatiga) → `ron::ser::to_string_pretty` con `PrettyConfig::default()` → `fs::write`. Orden deliberado: primero se forma el texto completo *antes* de tocar disco; un fallo de disco deja la memoria intacta.
2. **Cargar:** `fs::read_to_string` → `ron::from_str::<DatosCampana>` → escribir el recurso. No toca entidades: la batalla nueva la monta el Startup de 016 en el siguiente arranque (o el reinicio de mapa de 028).
3. **Arranque:** `desplegar_desde_reserva` lee el archivo directamente — sin F9 de por medio. Reservar la tecla para el «recargar campaña» explícito (y la salida de la pantalla de derrota, GDD 08) deja el arranque limpio.

La taxonomía de errores del diseño (doc 015) es **sin pánico en ninguno de los tres fallos**:

| Fallo | Qué hace | Por qué |
|---|---|---|
| archivo ausente en arranque | escuadra inicial de partida nueva (GDD 04 §Despliegue) | es el caso «primera vez», no un error |
| archivo ausente al cargar con F9 | aviso por consola, nada cambia | F9 sin save previo no debe romper la batalla en curso |
| archivo corrupto (RON inválido) | aviso por consola, nada cambia | un save roto no tumba el juego; el jugador puede volver a guardar |

`ron::from_str` devuelve `Err` con el detalle de sintaxis (línea/col) — el diseño lo imprime tal cual, que además sirve de pista para editar el archivo a mano.

## 5. Versionado: el agujero que 016 abre y hay que cerrar

El diseño de 015 **no incluye campo de versión**: el archivo es la forma desnuda de `DatosCampana`. Y 016 añade un campo (`fatiga`) a `VeteranoGuardado` en el mismo release — con serde por defecto, un campo ausente en el documento es **error de deserialización**: cualquier `campana_guardada.ron` escrito antes de 016 sería «corrupto» al leerse tras 016. El propio diseño ya lo roza: el aviso por archivo corrupto cubriría el caso, pero borra la campaña del jugador por un cambio de formato.

Mecanismos estándar para cerrarlo (decisión que compete al GDD, no a esta página):

- **`#[serde(default)]` en campos nuevos** — el de menor coste: los saves viejos cargan con el valor por defecto (`fatiga: 0` es justo el valor neutro). Sirve mientras los cambios sean aditivos y el default tenga sentido semántico.
- **Un `version: u32` en la cabecera** con `#[serde(default)]` para que los saves sin versión se lean como v0 — permite migraciones reales (renombrar campos, cambiar unidades) y detectar incompatibilidades de frente.
- Lo que **no** es versionado: el formato pretty de RON. Reordenar campos o cambiar el `PrettyConfig` no rompe nada (RON ignora el orden); romper es cambiar tipos o quitar campos.

Hasta que 015/016 se implementen, esto queda como nota: la página de diseño (GDD 04 §Campaña persistente) fija el **qué** del archivo; el **cómo se mantiene legible a través de las versiones** es la pieza que falta por fijar.

## Relacionado

- Qué viaja en el save y reglas de fatiga/despliegue (cifras): [GDD 04 §Campaña persistente y §Fatiga](../../gdd/04-progresion.md), con su diagrama `assets/04-progresion/vida-del-veterano.svg` (el veterano entre batallas), que esta página no duplica.
- Guardado automático en victoria y F9 en derrota: [GDD 08](../../gdd/08-victoria.md).
- El patrón tecla→evento→sistema: [cadena-de-mensajes.md](../sistema_combate/cadena-de-mensajes.md).
- El `World` como archipiélago de archivos de componentes que solo existe dentro del proceso (por eso nada de él viaja a disco): [world-mut.md](world-mut.md).
- Pasos de origen: [015](../../Parte1-Esqueleto/015-persistencia-camapaña-serde-ron.md) (structs, F5/F9, ejemplo de archivo real) y [016](../../Parte1-Esqueleto/016-despliegue-desde-la-reserva-de-veteranos.md) (lectura en arranque, fatiga, cadena `.chain()` de Startup).
