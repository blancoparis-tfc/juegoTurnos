# Informe de mejoras — Parte 1 (Esqueleto)

> **Estado: 📝 SOLO ANÁLISIS — no ejecutar de momento.** Informe creado el 2026-12-12 por
> petición explícita del humano tras cerrar la Parte 1 (rama `parte-1-completada`, commit
> `d1c1a1a`), y alojado en esta carpeta a su petición. **No** forma parte de `TODO.md` ni de
> ningún plan activo: cuando se decida actuar sobre algún punto, se abrirá un plan propio en
> `doc/todo/opencode/` con su verificación (convención de `doc/informes/readme.md`).

Fotografía del 2026-12-12 (plan 070): **8 módulos** en `src/`, **9 557 líneas** (≈2 168 de
producción y ≈7 389 de tests — un **77 %**), **208 tests en verde**, 21 sistemas registrados
(5 en `Startup` encadenado + 16 en `Update`), 5 recursos y 8 mensajes. `cargo clippy`:
**28 avisos**. La Parte 1 (docs 001–019) está completa; la Parte 2 arranca en el paso 020.

## 1. Organización actual de los ficheros

| Módulo | Líneas | Producción | Tests | Mecánica de la Parte 1 |
|---|---:|---:|---:|---|
| `game_systems.rs` | 2 488 | ≈419 | ≈2 069 | 002/003 (cola, PA, economía), 007 (movimiento), 009 (ronda), 011 (limpieza) |
| `combat_system.rs` | 1 866 | ≈427 | ≈1 439 | 004 (daño), 012 (contraataque), 013 (alcance), 017/018 (nivel, rasgos) |
| `render_system.rs` | 1 557 | ≈306 | ≈1 251 | 005/006 (hex↔píxel, picking), 008/010/013 (anillos), sincronización visual |
| `save_system.rs` | 1 114 | ≈342 | ≈772 | 015 (campaña RON), 016 (despliegue de veteranos) |
| `main.rs` | 878 | ≈163 | ≈715 | registro (plugins, recursos, mensajes, sistemas) + `configurar_escena` |
| `hex_grid.rs` | 869 | ≈247 | ≈622 | 002 (geometría cúbica), 005/006 (proyección e inversa) |
| `environment_system.rs` | 416 | ≈121 | ≈295 | 014 (día/noche, clima, bonos de terreno) |
| `ui_system.rs` | 369 | ≈143 | ≈226 | 019 (HUD superior + panel de unidad) |

Observaciones:

- **Crate único en la raíz del repo** (decisión del 2026-11-29): acertada para esta escala;
  no hay justificación aún para un workspace.
- **El 77 % de tests es deliberado** (regla 1:1 «un SVG por test» de `doc/tests/`): los tests
  viven inline en cada módulo (`#[cfg(test)]`) y cada batería tiene su documento y sus SVGs.
  La convención es coherente en los 8 módulos — no romperla.
- **Los 8 módulos actuales son 8 de los 17 objetivos del GDD 11** (`doc/gdd/11-arquitectura.md`);
  los 9 restantes (`pathfinding_system`, `ai_system`, `camera_system`, `vfx_system`,
  `audio_system`, `battle_end_system`, `shop_system`, `map_generator`…) pertenecen a las
  Partes 2 y 5 y aparecerán cuando les toque.
- **`main.rs` cumple su rol de GDD 11** («el punto de registro»): solo ~163 líneas de
  producción (plugins, recursos, mensajes, sistemas y `configurar_escena`).
- **`RADIO_HEXAGONO` está definida una sola vez** (`render_system.rs:21`) — sin duplicaciones.

## 2. Propuestas de organización de ficheros

1. **No reestructurar módulos ahora.** Los docs de paso son la especificación y citan
   ficheros concretos; el mapa de arquitectura (`doc/arquitectura/readme.md`) los mapea con
   `archivo:línea`. Mover código hoy rompería ambas referencias sin ganar nada: la
   consolidación natural llega con la Parte 2, que añadirá los 9 módulos restantes del GDD 11.
2. **Dividir `game_systems.rs` solo si crece.** Es el mayor fichero (2 488 líneas) y un
   recogedor de dominios (turnos + PA + economía + input + cola). Sus ≈419 líneas de
   producción siguen siendo manejables y las secciones internas (`// 1. COMPONENTS`…) ayudan.
   Disparador sugerido: superar ~600 líneas de producción o llegar la IA (023), que consume
   el mismo ciclo y tentará instalarse ahí — en ese caso extraer `turnos.rs` / `economia.rs`
   / `ordenes.rs` con su plan propio y actualización del mapa.
3. **Extraer `configurar_escena` cuando llegue el 022.** Hoy (`main.rs:113`) monta cámara,
   enemigo de prueba y constantes de la escena; con generación procedural de mapas ese
   código migrará a `map_generator.rs` (o `escena.rs`) según el GDD 11. De momento no hay
   prisa.
4. **Vigilar las constantes compartidas.** `RADIO_HEXAGONO` vive en `render_system.rs` pero
   la consumen `main.rs` y la lógica (despliegue, tests de `a_pixel`). Con un único
   consumidor extra no pasa nada; cuando aparezcan cámara (024) y minimapa (044) como más
   lectores, valorar un `constantes.rs` pequeño o subirlo a `hex_grid.rs` (es geometría).
5. **Mantener los tests inline.** No moverlos a `tests/` (integración): el patrón
   `MinimalPlugins` + batería documentada funciona, y la correspondencia módulo↔batería de
   `doc/tests/` se perdería.
6. **Índice opcional de la carpeta.** `doc/Parte1-Esqueleto/` acumula 19 docs numerados +
   `readme.md` + este informe. Si se suman más informes, el readme de la Parte 1 podría
   enlazarlos (hoy el readme es hoja de ruta de los pasos, no índice).

## 3. Deudas técnicas vivas (mapa de arquitectura)

Del inventario de `doc/arquitectura/readme.md` (§7), las abiertas:

| Deuda | Qué es | Cuándo atacarla |
|---|---|---|
| 2 | El `Update` no está encadenado: 15 sistemas en tupla suelta + la excepción `procesar_subida_nivel.after(procesar_combate)`; el orden solo se garantiza por convención | **Antes de la IA (023)** o de cualquier sistema con dependencia de orden |
| 7 | `EstadoGuardia` (`game_systems.rs:40`) no lo lee ni lo escribe ningún sistema | Guardia activa (GDD 03) o borrarlo |
| 8 | `CasillaBajoCursor` (`render_system.rs:39`) es código muerto desde el 007 | Previsualización de ruta (021) o borrarlo |
| 9 | Dos cámaras → `detectar_clic_tablero` sale por `Err` (comportamiento testeado) | Se convierte en bug con el minimapa (044) |
| 14 | No existen el guardado automático de la victoria ni el F9 de la derrota (GDD 08); además el archivo es `campana_guardad.ron` en código frente a `campana_guardada.ron` en el doc 015 (decisión humana del plan 065: manda el código) | con el 027/028 (victoria) |
| 15 | `EventoSubidaNivel` nace sin lector; sus campos `entidad` y `nuevo_nivel` se escriben pero nadie los lee | textos flotantes (025) |
| 16 | El HUD cubre el 100 % de la ventana y `detectar_clic_tablero` no comprueba si el cursor está sobre la UI: un clic en un panel emite también la orden de la casilla de debajo | **antes del minimapa (044/046)** |

## 4. Informe de 2026-12-08: qué sigue abierto

Cruce del `doc/informes/2026-12-08-revision-codigo.md` con el código de hoy (las líneas citadas
allí eran de su fotografía; aquí se verificó contra `src/` actual):

1. **Doble muerte → XP duplicada: SIGUE ABIERTO (verificado).** `procesar_combate`
   (`combat_system.rs:205-232`) no comprueba si el defensor ya está abatido antes de aplicar
   daño: un segundo `EventoAtaque` sobre una entidad en ≤0 HP (doble golpe en el mismo fotograma
   con 2 PA, antes del despawn diferido de `gestionar_bajas`) vuelve a marcar `murio`, suma
   **otros +50 XP** y emite **otro** `EventoUnidadEliminada`. Arreglo: `continue` si
   `vida_actual <= 0` antes de restar. **Prioridad alta** (impacta jugabilidad y la economía de
   XP del 017).
2. **La elevación vive en la unidad, no en la casilla: SIGUE ABIERTO.**
   `sistema_movimiento_tactico` no toca `Elevacion` (cero referencias en `game_systems.rs`);
   solo `desplegar_desde_reserva` la deriva del terreno al desplegar. Una unidad que se mueve
   de una montaña a una llanura **conserva su bono de altura para siempre**. Arreglo: leer el
   terreno/elevación de `TableroTactico` al resolver el combate, o actualizar `Elevacion` al
   mover. Prioridad media (afecta al balance del 004).
3. **El `Update` no encadenado no garantiza orden: SIGUE ABIERTO** (= deuda 2). Riesgos
   jugables reales (Espacio + clic en el mismo fotograma actuarían sobre la unidad siguiente).
4. **`calcular_linea_de_tiempo` solo corre en `Startup`: SIGUE ABIERTO** (apunte de la deuda
   12). Una unidad spawnada a mitad de partida no entra en la cola. Importará con las oleadas
   (030); hoy la escena es fija.
5. **`procesar_combate` confía ciega en el emisor: SIGUE ABIERTO.** No valida bandos ni
   distancia; el único emisor actual (clic contextual) ya lo garantiza. Crítico cuando exista
   IA (023): validar ahí convierte el sistema en contrato propio.
6. **Descarte silencioso si falta `Experiencia`: SIGUE ABIERTO.** Los `if let Ok` de
   `combat_system.rs:206/220` tragan la ausencia del componente; un `debug_assert!` o exigir
   el componente en la query haría el fallo ruidoso.
7. **Clippy: de 15 avisos (2026-12-08) a 28 hoy.** Reparto: estilo (6 «empty line after doc
   comment», 4 `if` colapsables, 3 tipos complejos, 2 `clone` sobre `Copy`, 1 `sort_by_key`,
   1 `is_multiple_of`, 1 `vec!` inútil, 1 variable `e` sin usar, 1 lista de doc sin indentar),
   API (1 función con 9 argumentos — `actualizar_indicadores_rango`), y **código muerto**:
   `EstadoGuardia`, `CasillaBajoCursor`, `Elevacion::Montana`, `TipoTerreno::{Bosque, Casa,
   Agua}`, `EventoUnidadEliminada.asesino` y `EventoSubidaNivel.{entidad, nuevo_nivel}`. De
   los avisos de estilo, **8 son auto-arreglables** con `cargo clippy --fix`; los de código
   muerto exigen decisión (implementar, anotar con `#[allow(dead_code)]` o borrar).

## 5. Números de diseño frente a código (desvíos menores, todos apuntados)

- **`campana_guardad.ron`** (código, `save_system.rs:13`) vs `campana_guardada.ron` (doc 015 y
  GDD): manda el código; la discrepancia vive en la deuda 14 del mapa.
- **Ingresos simulados +30 por ronda** (`game_systems.rs:300`): `TipoTerreno::Casa` existe
  pero ninguna producción lo coloca (clippy: `Casa` never constructed); los ingresos reales
  desde el tablero llegarán con el 022/029.
- **Tablero fijo 3×3 con una sola `Montana`**: `Bosque`, `Casa` y `Agua` no se construyen en
  producción — el 022 (generación procedural) los dará uso.
- **Zonas de despliegue fijadas** a `(0,1)`/`(0,2)`/`(-1,2)`: la selección por el jugador
  queda pendiente del doc 016.
- **`EventoUnidadEliminada.asesino` sin leer**: el reparto de XP con «verdugo único» del
  concepto `doc/conceptos/sistema_combate/reparto-de-xp.md` no está implementado; la XP va
  solo al atacante (correcto según el GDD 03 actual).

## 6. Recomendaciones priorizadas

| # | Prioridad | Mejora | Dónde | Cuándo |
|---|---|---|---|---|
| 1 | Alta | Guardar contra la doble muerte antes de aplicar daño | `combat_system.rs:205-232` | cuanto antes (jugabilidad) |
| 2 | Alta | Encadenar el grupo crítico del `Update` (`.chain()` o `before/after`) | `main.rs:87-109` (deuda 2) | antes de la IA (023) |
| 3 | Media | El HUD no debe comerse los clics del tablero | `detectar_clic_tablero` (deuda 16) | antes del minimapa (044/046) |
| 4 | Media | Modelo de elevación: del componente de unidad al terreno | `combat_system.rs` + `game_systems.rs` | antes de que la IA explore alturas |
| 5 | Media | Limpieza de clippy en dos tandas: `cargo clippy --fix` (8) + decisión de los muertos | todo `src/` | cuando haga falta aire |
| 6 | Baja | Validar emisor en `procesar_combate` (bandos, distancia) | `combat_system.rs` | con la IA (023) |
| 7 | Baja | Ingresos reales desde las casas del tablero | `game_systems.rs:300` | con el 022/029 |
| 8 | Baja | Decidir el nombre definitivo del `.ron` | `save_system.rs:13` (deuda 14) | decisión del humano |

## 7. Lo que está bien y no se toca

- La **matemática cúbica** (`hex_grid.rs`) es impecable y muy testada: invariante, métrica,
  redondeo cúbico verificado por fuerza bruta sobre 1 936 puntos.
- El **patrón de mensajes con cursor por sistema** y la separación lógica/visual son
  correctos; las cadenas vía `commands.queue` (contraataque, subida de nivel) funcionan.
- **208 tests en verde** con 8 baterías documentadas y regla 1:1 de SVGs; `MinimalPlugins`
  siempre (nunca `DefaultPlugins` en tests).
- El **`Startup` está encadenado** y el `LogPlugin` configurado explícitamente; las trazas
  con emoji son la herramienta de verificación de los pasos.
- El **mapa de arquitectura y el GDD están sincronizados** (plan 070): citas verificadas,
  regla 1 de mantenimiento aplicada, matriz 001–019 en ✅.
- Los comentarios explican el **porqué** y todos los identificadores están en español.

---

*Este informe no se ejecuta ni se signa. Enlaces: deudas vivas en
[`doc/arquitectura/readme.md`](../arquitectura/readme.md) §7; revisión anterior en
[`doc/informes/2026-12-08-revision-codigo.md`](../informes/2026-12-08-revision-codigo.md);
pendientes activos en [`TODO.md`](../../TODO.md); diseño canónico en
[`doc/gdd/readme.md`](../gdd/readme.md).*