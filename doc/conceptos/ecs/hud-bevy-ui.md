# El HUD en Bevy UI: nodos FlexBox y enlaces reactivos, no sprites en el mundo

> Concepto (paso [019](../../Parte1-Esqueleto/019-interfaz-visual-pantalla.md)). Página de vocabulario al estilo de [el-sprite.md](el-sprite.md): qué es un `Node`, dónde vive el texto, por qué el árbol UI **no** usa `Transform` ni coordenadas de mundo, y cómo el HUD «se refresca solo» enlazándose con `is_changed()` a los recursos del juego. La ficha canónica del HUD (textos, colores, fuentes, medidas, la ampliación de 032) está en el [GDD 09 §HUD](../../gdd/09-ui-controles.md) — aquí se enlaza, no se copia.
>
> **Estado honesto:** `src/ui_system.rs` **no existe todavía** y `src/main.rs` solo añade `DefaultPlugins`. Los datos que el 019 enlaza ya viven en el código (`TesoreriaJugador`, `ColaIniciativa`, `Estadisticas`, `PuntosAccion`, `PerfilCombate`, `Experiencia` en `src/game_systems.rs` / `combat_system.rs`); `EntornoBatalla` (clima/ronda) y `xp_para_siguiente_nivel()` llegan con 014/017. Todo el módulo es 📝 según el GDD.

## 1. Tres palabras nuevas: `Node`, `Text`, marcador

Una interfaz en Bevy UI es **un árbol de entidades** cuyo componente central es `Node`: una caja FlexBox (estilo CSS/Tailwind) con campos verificados en la fuente de 0.20.1 — `display` y `position_type` (`bevy_ui-0.20.1/src/ui_node.rs:485+`), `width`/`height` (`:554/:559`), `align_items` (`:593`), `justify_content` (`:634`), `flex_direction` (`:736`), más `padding`/`margin` como `UiRect` (`geometry.rs:704+`). No hay `Transform`, ni coordenadas de mundo: el `Node` se coloca **contra la ventana**, en el espacio de layout que la cámara UI proyecta a píxeles. Es un quinto espacio de coordenadas junto a los cuatro de [camara-y-espacios-de-coordenadas.md](camara-y-espacios-de-coordenadas.md), y la razón por la que el HUD no se mueve aunque la cámara haga zoom.

Sobre ese andamiaje, las piezas del 019:

| Componente | Qué es | Dato verificado en 0.20.1 |
|---|---|---|
| `Text` | el widget de texto: **una sola cadena** | `pub struct Text(pub String)` — `bevy_ui-0.20.1/src/widget/text.rs:128` (por eso el 019 reasigna `texto.0 = format!(…)`) |
| `TextFont` / `TextColor` | estilo por nodo: fuente/tamaño y color | en el mismo módulo de texto; un `Handle<Font>` pesado vive en `Assets`, como el `Image` de [el-sprite.md](el-sprite.md) |
| `TextoInfoEntorno` / `TextoInfoUnidad` | **componentes marcador** (struct de unidad, sin datos) | el patrón que `render_system.rs` ya usa con `CasillaVisual`: servir para filtrar queries sin portar información |

El marcador es la clave de que el HUD sea reactiva: en vez de guardar «la entidad del texto del oro» en un recurso, el sistema de actualización **pregunta al World** (`Query<&mut Text, With<TextoInfoEntorno>>`). El árbol UI es una estructura de datos del World más, con las mismas reglas de préstamo y queries que cualquier sistema de juego.

## 2. El árbol que construye `configurar_hud` (Startup)

El 019 monta el HUD con un sistema `Startup` que spawnea tres niveles: un nodo raíz a pantalla completa (`flex_direction: Column`, `justify_content: SpaceBetween` — el FlexBox que empuja un panel arriba y otro abajo), dos paneles con `BackgroundColor` translúcido y padding, y dentro de cada panel un nodo hoja con `Text` + `TextFont` + `TextColor`. Los colores y tamaños concretos son del GDD 09 §HUD.

![árbol de nodos del HUD del 019: raíz Flexbox, dos paneles, hojas de texto con marcador](assets/hud-bevy-ui/arbol-nodos-hud.svg)

Dos detalles de la fuente que ahorran sorpresas:

- **El nodo raíz no necesita un marcador especial**: en 0.20.1 un `Node` **sin padre** es raíz de UI y se asocia a la cámara por `ComputedUiTargetCamera` (propagación de jerarquía, `bevy_ui-0.20.1/src/lib.rs:173`); sin `UiTargetCamera` explícito va a la cámara UI por defecto — la marcada `IsDefaultUiCamera` o, en su ausencia, la de mayor prioridad (`ui_node.rs:3403-3408`). Ojo con esto: hoy `main.rs` **no spawnea ninguna cámara** (lo apunta [camara-y-espacios-de-coordenadas.md](camara-y-espacios-de-coordenadas.md)); sin cámara no hay UI **ni** mundo visibles.
- **El orden de dibujo de la UI es otro espacio Z**: los nodos se apilan en `UiStack` de atrás hacia adelante según profundidad y `ZIndex`/`GlobalZIndex` (`bevy_ui-0.20.1/src/stack.rs:20-38`). No compiten con los Z de `Transform` del mundo (0/5/6/10/20 del GDD 01): la UI siempre va encima del tablero, y por eso el minimapa y los carteles no necesitan recalcular su Z contra las fichas.

## 3. El enlace reactivo: dos paneles, dos estrategias

`actualizar_hud_tactico` (Update) mantiene los textos. El mecanismo de «¿refresco o no?» es el de [deteccion-de-cambios.md](deteccion-de-cambios.md): `Res<T>` + `is_changed()` sobre los **recursos**, no sobre las entidades.

![flujo reactivo del HUD: recursos y cola a la izquierda, compuertas de refresco en el medio, nodos Text a la derecha](assets/hud-bevy-ui/flujo-reactivo-hud.svg)

- **Panel superior (oro/entorno):** con compuerta. Se reescribe solo cuando `tesoreria.is_changed() || entorno.is_changed()`. Como los datos vienen de **recursos**, `is_changed()` es exacto: los mutan sistemas concretos (`sistema_economia_ronda`, y el futuro 014) y no hay ruido de otras fuentes. El texto además se construye entero de una (`format!` → `texto.0 = …`): no se parchean trozos, se reemplaza la cadena completa.
- **Panel de unidad (ficha del turno):** **sin compuerta**: cada fotograma lee `cola.orden_unidades[indice_actual]` y reconstruye la ficha. No es un descuido del 019 — es la forma barata de que «la ficha siempre refleja la verdad del World» sin suscribirse a seis componentes distintos (`Estadisticas`, `PuntosAccion`, `PerfilCombate`, `Experiencia`…) con sus `Ref<T>`/`Changed<T>`. Un `format!` por fotograma con ≤5 unidades es insignificante, y el enlace queda **idempotente**: no hay estado que refrescar al que olvidar un evento. Cuando el coste importe (muchos nodos, formateos caros), la migración natural es poner compuertas por componente — y ahí vuelve el patrón de la compuerta del panel superior.

Los dos queries separados (`With<TextoInfoEntorno>, Without<TextoInfoUnidad>`) existen porque ambos nodos hoja llevan `&mut Text`: sin separar, el mismo sistema pediría dos préstamos mutables ambiguos sobre el mismo componente. Es la misma disciplina de préstamos que explica [comandos-diferidos.md](comandos-diferidos.md). Y `single_mut()` se envuelve en `if let Ok` aunque el marcador garantice un único nodo: defensivo sin coste.

## 4. Cuidados al implementar (019 y lo que trae después)

- **El HUD lee, nunca muta reglas.** No hay ni un `ResMut` en `actualizar_hud_tactico`: es la capa de presentación del patrón decisión/resolución de [cadena-de-mensajes.md](../sistema_combate/cadena-de-mensajes.md). Si mañana el HUD quisiera un botón (029 tienda), el botón emitirá un mensaje, no tocará la tesorería.
- **El ratón sobre UI no es un clic de tablero.** El diseño cierra esa interferencia en 046: `detectar_clic_tablero` aborta si el cursor está sobre UI (GDD 09 §legibilidad). Con `UiPickingPlugin` de 0.20.1 (`lib.rs:61`) hay con qué implementarlo: el picking de UI decide si el puntero «toca» un nodo.
- **El panel inferior del 032** (dos columnas, controles contextuales, aviso de turno de IA) amplía este árbol con más nodos, no con otro mecanismo: más hojas con marcadores nuevos y más ramas de `format!` en el sistema reactivo.

## Relacionado

- Ficha canónica del HUD (textos, colores, medidas, 032): [GDD 09 §HUD](../../gdd/09-ui-controles.md).
- Los otros espacios de coordenadas y por qué la cámara importa: [camara-y-espacios-de-coordenadas.md](camara-y-espacios-de-coordenadas.md).
- `is_changed()` y los recursos: [deteccion-de-cambios.md](deteccion-de-cambios.md).
- Componentes ligeros en la entidad vs recursos pesados en `Assets`: [el-sprite.md](el-sprite.md).
- Por qué las queries se separan con `With`/`Without`: [comandos-diferidos.md](comandos-diferidos.md).
- Paso de origen: [019](../../Parte1-Esqueleto/019-interfaz-visual-pantalla.md) (árbol completo, sistema reactivo y las trazas para verificarlo).
