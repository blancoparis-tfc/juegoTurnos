# Informe de revisión de código — 2026-12-08

> **Estado: 📝 EN ANALYSIS — no ejecutar de momento.** Documento guardado por petición
> explícita del humano el 2026-12-08 «para analizarlas más adelante». **No** forma parte
> de `TODO.md` ni de ningún plan activo: cuando se decida actuar sobre algún punto, se
> abrirá un plan propio en `doc/todo/opencode/` con su verificación.

Revisión de los 5 módulos de producción (`src/main.rs`, `src/hex_grid.rs`,
`src/game_systems.rs`, `src/combat_system.rs`, `src/render_system.rs`) sobre el estado
del 2026-12-08 tras los planes 046/047/048: **112 tests en verde**, `cargo clippy` con
15 avisos. Las líneas citadas son de esa fotografía; el código puede haber cambiado.

## 🐛 Posibles errores (por severidad)

### 1. Doble muerte en el mismo fotograma → XP duplicada y doble mensaje de bajas

`procesar_combate` (`combat_system.rs:99-171`) procesa todos los `EventoAtaque` del frame
en bucle, pero el despawn de `gestionar_bajas` es **diferido** (se aplica al final del
schedule). Si el héroe tiene 2 PA y ataca dos veces al mismo enemigo en un fotograma
(doble clic rápido), el primer golpe lo deja en ≤0 HP y el **segundo golpe procesa
igual**: vuelve a marcar `murio`, suma **otros +50 XP** y emite **otro**
`EventoUnidadEliminada`.

**Arreglo posible**: antes de aplicar daño, comprobar `vida_actual > 0` (o un marcador
`Muerto`) y hacer `continue` si ya está abatido.

### 2. La elevación vive en la unidad, no en la casilla

`Elevacion` es un componente de la unidad (`combat_system.rs:43`), pero conceptualmente
es del **terreno**. El héroe nace con `Elevacion::Colina` en `main.rs:129` — si se mueve
a una llanura **mantiene el +15% de altura para siempre** (y un enemigo podría heredar
bonos al revés). Además hay una incoherencia de modelado: la casilla `(0,1)` es
`TipoTerreno::Montana` pero la unidad dice `Colina` — dos escalas distintas para lo
mismo.

**Arreglo posible**: leer la elevación de `TableroTactico.casillas[pos]` al resolver el
combate (o unificar `TipoTerreno`/`Elevacion`).

### 3. El `Update` no encadenado **no garantiza orden**

`main.rs:71-84` añade los 9 sistemas en una tupla **sin `.chain()` ni `.before()`/`.after()`**:
Bevy los puede ejecutar en paralelo o en orden indeterminado. `AGENTES.md` dice que «el
orden importa», pero el código no lo fuerza. Riesgos concretos:

- `gestionar_avance_turno` podría correr **antes** que `sistema_movimiento_tactico`:
  pulsar Espacio y clic en el mismo fotograma movería/atacaría la unidad **siguiente**.
- `procesar_combate` podría correr antes que su emisor → el ataque se resolvería un
  frame tarde (o nunca en ese frame).

**Arreglo posible**: `.chain()` en el grupo crítico (o
`procesar_combate.after(sistema_movimiento_tactico)` etc.). Es la deuda 2 del mapa ECS,
pero con consecuencias jugables reales.

### 4. `calcular_linea_de_tiempo` solo corre en `Startup`

`game_systems.rs:85`: cualquier unidad spawnada después (aliados, refuerzos) **nunca
entra en la cola de iniciativa**. Y al revés: `gestionar_bajas` no purga la cola (deuda
12 documentada), así que una unidad muerta puede seguir siendo la «activa» (el movimiento
la descarta, pero el jugador debe pulsar Espacio a ciegas para avanzar).

### 5. `procesar_combate` confía ciega en el emisor

No valida que atacante y defensor sean de **bandos distintos** ni que estén
**adyacentes** (`combat_system.rs:99-109`). Hoy el único emisor (clic en vecino) ya
garantiza eso, pero en cuanto exista IA o contraataques (doc 012), un emisor bugado
podría resolver ataques imposibles. Validar ahí convierte el sistema en contrato propio.

### 6. Descarte silencioso si falta `Experiencia`

El bug del doc 010 (daño sin traza si falta el componente) sigue siendo posible por
construcción: `if let Ok` en `combat_system.rs:149/157`. El test del plan 047 lo guarda
para la escena actual, pero una unidad nueva spawnada sin `Experiencia` volvería a
romperlo en silencio. Un `debug_assert!` o exigir el componente en la query haría el
fallo ruidoso.

## 💡 Mejoras (sin urgencia)

- **`detectar_clic_tablero` debería ir en `PostUpdate` tras `TransformSystems::Propagate`**
  — su propia doc (`render_system.rs:151-153`) lo dice; hoy funciona solo porque la
  cámara es estática.
- **Indicadores O(6·U)**: `actualizar_indicadores_rango` (`render_system.rs:261-263`)
  hace un `find` sobre todas las unidades por cada vecino. Con 6 vecinos y decenas de
  unidades ya se nota; un `HashMap<HexCoord, Entity>` construido una vez lo vuelve O(1)
  por vecino.
- **8 `dead_code` + 15 avisos de clippy**: los variantes `Cabelleria`/`Montana`/`Bosque`/
  `Casa`, `EstadoGuardia`, `CasillaBajoCursor` y los campos `asesino`/`nivel`/
  `vida_maxima` sin leer. O se implementan (la guardia y el nivel están en el GDD) o se
  marcan `#[allow(dead_code)]` con nota, para que los avisos reales destaquen.
- **Clippy concretos**: `sort_by(|a,b| b.1.cmp(&a.1))` → `sort_by_key`
  (`game_systems.rs:100`); las `Query<(...)>` gigantes merecen alias de tipo;
  `actualizar_indicadores_rango` tiene 8 argumentos.
- **`HexCoord` le falta `Sub`/`Neg` y una línea Bresenham** — necesarios para
  pathfinding (docs 021+) y rangos a distancia; hoy solo hay suma y vecinos radio-1.
- **Economía simulada**: los +30 de `game_systems.rs:275` deberían leer las casillas
  `TipoTerreno::Casa` del tablero (el variante ya existe, sin usar).
- **Espacio múltiples por frame**: varias pulsaciones seguidas saltan varias unidades;
  conviene un `just_pressed` con consume o limitarlo a 1 evento por frame.
- **Desvío de recuento en el mapa de arquitectura**: la sección «Cómo comprobar que este
  mapa sigue fresco» (`doc/arquitectura/readme.md:208-212`) cuenta 10 andamios de test
  (30 líneas), pero el grep actual da **11** (31): falta `GolpePendiente`
  (`src/main.rs:252`, andamiaje de `main::tests` añadido con la regresión del enemigo del
  doc 010 — planes 046/047). El resto cuadra (20 `derive` de producción: 11 Component +
  4 Resource + 5 Message; 10 registros de `main.rs`). Detectado el 2026-12-08 en la
  comprobación de arranque; el humano prefirió solo anotarlo.

## Lo que está bien y no se tocó

La matemática cúbica (`hex_grid.rs`) es impecable y muy bien testada (invariante,
métrica, redondeo cúbico); la separación lógica/visual y el patrón de mensajes con
cursores por sistema son correctos; los comentarios explican el *porqué*. Las deudas
conocidas (purga de cola, IA enemiga, subida de nivel) ya están documentadas en el mapa
ECS (`doc/arquitectura/readme.md`) y en `TODO.md`.