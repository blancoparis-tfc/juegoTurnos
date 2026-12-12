# Batería de tests de `ui_system.rs`

> **Estado: ✅ implementada — 8 tests** en `ui_system::tests` (de 208 totales del crate). Cubren la
> construcción del HUD del doc 019 (`configurar_hud_tactico` en `Startup`) y el refresco en vivo de
> sus dos paneles (`actualizar_hud_tactico` en `Update`): la barra superior (oro, ronda, momento y
> clima con su gating `is_changed()`) y el panel de la unidad activa (ficha completa con bando,
> nivel, XP/umbral, PV, PA, ataque, defensa, alcance y rasgos). Números y contrato de diseño:
> [GDD 09 — Interfaz, indicadores y controles](../gdd/09-ui-controles.md).
>
> **Regla 1:1**: cada test tiene su figura en la columna «Figura» (verificable con
> [`verificar-1a1.py`](verificar-1a1.py)).

Esta es la batería del **HUD táctico del doc 019**: el módulo `ui_system` nace como WIP sin
commitear (2 componentes marcadores + 2 sistemas) y el plan 069 lo limpia, lo testea y lo registra
en `main.rs` (el `Startup` pasa a 5 eslabones con `configurar_hud_tactico` al final; el `Update`
acoge `actualizar_hud_tactico`). Los sistemas solo tocan componentes de datos (`Text`, `Node`,
marcadores) y los tres recursos que ya vivían en otros módulos, así que **no hacen falta espías ni
gatillos**: el texto renderizado es el estado observable. Ojo con Bevy 0.20: `Text` arrastra `Node`
por require y `Node` arrastra `BackgroundColor`, así que el HUD son 5 entidades con `Node` y solo
los 2 paneles llevan fondo opaco (el bloque 1 lo fija).

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test ui_system::tests              # toda la batería
cargo test ui_system::tests::nombre      # un test concreto
cargo test                             # el crate entero (208 tests)
```

## El andamiaje: qué es y por qué existe

Los tests montan un `App` aislado con `MinimalPlugins` (regla del repo: **nunca
`DefaultPlugins`** en tests — abriría ventana y audio). Tres piezas:

| Pieza | Qué es | Por qué |
|---|---|---|
| `app_hud()` | `App::new()` + `MinimalPlugins` + los 3 recursos que lee el sistema (`TesoreriaJugador`, `EntornoBatalla`, `ColaIniciativa`) + la cadena real de registro (`Startup` con `configurar_hud_tactico`, `Update` con `actualizar_hud_tactico`) | Sin `init_resource` los `Res` panicían en la validación; registrar los dos sistemas replica el `main.rs` del plan 069. App **nueva por test**: cero filtraciones de estado. |
| `unidad_en(app, bando_jugador)` | Spawnea una unidad con el bundle que lee la query de la ficha (`Unidad`, `Estadisticas` 40/50, `PuntosAccion` 1/2, `PerfilCombate` 25/10/1 con `[InfanteriaLigera]`, `Experiencia` nivel 1 con 50 XP) | Son valores fijos y reconocibles: el bloque 2 afirma el texto **exacto** que debe salir. Sin `PosicionHex`: el HUD no mira el tablero, solo la cola y los componentes. |
| `texto_entorno(app)` / `texto_unidad(app)` | Leen el `Text` del marcador correspondiente con `query_filtered + single().unwrap()` | El texto es el estado observable del HUD; no se necesita cámara ni render para leerlo. |

El test del bloque 1 registra **solo el `Startup`** (sin recursos ni `Update`): así el HUD se
observa en su estado de nacimiento, con los textos placeholder intactos («Cargando entorno...» /
«Esperando turno...»), antes de que ningún refresco los pise.

## Los 8 tests, por bloque

### Bloque 1 — Construcción del HUD

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `el_hud_crea_los_dos_paneles_con_sus_textos_iniciales` | Solo `Startup`: nacen raíz + 2 paneles (3 `Node` de estructura), los 2 textos con sus marcadores cruzados y los textos placeholder exactos; en Bevy 0.20 son 5 entidades con `Node` (los textos arrastran `Node`+`BackgroundColor` por require) y solo los 2 paneles tienen fondo opaco | Es el contrato de nacimiento del doc 019: si alguien toca la jerarquía o los colores del GDD 09 (dorado `srgb(0.95,0.85,0.45)` sobre `srgba(0.08,0.10,0.14,0.85)`, fuente 18; panel fuente 16, ancho máx. 420), este test lo ve. El recuento de `Node` (5, no 3) documenta el require de Bevy 0.20 para que nadie «arregle» el conteo. | [ui-el_hud_crea_los_dos_paneles_con_sus_textos_iniciales.svg](bateria-tests/ui-el_hud_crea_los_dos_paneles_con_sus_textos_iniciales.svg) |

### Bloque 2 — Actualización en vivo

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `la_barra_superior_refleja_oro_ronda_momento_y_clima` | Con oro 120, ronda 3, Noche y Lluvia, el texto sale `Oro: 120  |  Ronda: 3  |  Momento: Noche  |  Clima: Lluvia  |  [Espacio] Fin Turno  [F5] Guardar` | Es el contrato de texto del GDD 09 (019): el formato exacto, incluido el `{:?}` de momento/clima y la ayuda de teclas. Si cambia el formato, la documentación y este test cambian a la vez. | [ui-la_barra_superior_refleja_oro_ronda_momento_y_clima.svg](bateria-tests/ui-la_barra_superior_refleja_oro_ronda_momento_y_clima.svg) |
| `sin_cambios_en_tesoreria_ni_entorno_el_texto_no_se_refresca` | Cambia solo la vida de una unidad (componente ajeno) y se actualiza: la barra se queda idéntica | El gating `is_changed()` es decisión de diseño del GDD 09 («dos capas reactivas»): la barra se refresca en el fotograma del cambio, no en cada frame. Sin este test, alguien podría quitar la puerta «por simplificar» y la barra se reescribiría 60 veces por segundo. | [ui-sin_cambios_en_tesoreria_ni_entorno_el_texto_no_se_refresca.svg](bateria-tests/ui-sin_cambios_en_tesoreria_ni_entorno_el_texto_no_se_refresca.svg) |
| `al_cambiar_el_oro_la_barra_superior_se_refresca` | Primera pasada nace con `Oro: 0` (defecto); al poner 45 y actualizar, la barra empieza por `Oro: 45` | El disparador positivo de la puerta anterior: el change tick se consume al leer y el refresco ocurre en el fotograma del cambio. Pareja de `sin_cambios_…`: las dos mitades del gating. | [ui-al_cambiar_el_oro_la_barra_superior_se_refresca.svg](bateria-tests/ui-al_cambiar_el_oro_la_barra_superior_se_refresca.svg) |
| `el_panel_de_unidad_muestra_la_ficha_completa_de_la_unidad_activa` | Con la unidad en `orden_unidades[0]`, el texto es la ficha exacta: `TURNO ACTIVO (ALIADO)` · `Nivel: 1 (50/200 XP)` · `Vida (PV): 40/50  |  PA: 1/2` · `Ataque: 25  |  Defensa: 10  |  Alcance: 1` · `Rasgos: [InfanteriaLigera]` | Es la ficha del doc 019 tal y como la lista el GDD 09. El umbral (200) sale de `xp_para_siguiente_nivel()` = `100 × (nivel + 1)` — el mismo número que consume `procesar_subida_nivel` (GDD 04): si el umbral cambiara, el HUD mentiría sobre la subida. | [ui-el_panel_de_unidad_muestra_la_ficha_completa_de_la_unidad_activa.svg](bateria-tests/ui-el_panel_de_unidad_muestra_la_ficha_completa_de_la_unidad_activa.svg) |
| `la_unidad_enemiga_se_muestra_como_enemigo` | Con `bando_jugador = false`, el panel empieza por `TURNO ACTIVO (ENEMIGO)` | El bando lo decide `PerfilCombate.bando_jugador` (el mismo dato que usan los anillos de `actualizar_indicadores_rango`): la ficha debe decir ALIADO/ENEMIGO, no suponerlo. | [ui-la_unidad_enemiga_se_muestra_como_enemigo.svg](bateria-tests/ui-la_unidad_enemiga_se_muestra_como_enemigo.svg) |
| `cola_vacia_el_panel_de_unidad_no_se_toca` | Hay unidad spawneada pero la cola está vacía: el panel se queda en `Esperando turno...` | El `return` temprano ante `orden_unidades.is_empty()` es el estado «nadie en turno» (arranque, o entre purgas). Sin él, `orden_unidades[0]` panicaría con índice fuera de rango. | [ui-cola_vacia_el_panel_de_unidad_no_se_toca.svg](bateria-tests/ui-cola_vacia_el_panel_de_unidad_no_se_toca.svg) |
| `la_entidad_activa_invalida_no_rompe_el_panel` | La cola apunta a una entidad fantasma (`spawn_empty`): la query no la encuentra, el frame termina sin pánico y el texto sigue intacto | La cola puede quedar desfasada un fotograma (despawns de `gestionar_bajas` sin purga aún); el `if let Ok` del sistema es la red de seguridad. Este test la ejercita: un fantasma no debe tumbar la partida. | [ui-la_entidad_activa_invalida_no_rompe_el_panel.svg](bateria-tests/ui-la_entidad_activa_invalida_no_rompe_el_panel.svg) |

## Qué NO cubre todavía

- **El renderizado real**: los tests leen los `Text` en memoria, no pintan píxeles. La ventana, la
  cámara y los fuentes los trae `DefaultPlugins` en la app real; aquí `MinimalPlugins` basta porque
  los sistemas solo tocan datos.
- **La barra inferior en dos columnas del doc 032** (stats compactas + controles contextuales
  `[H] …`, el aviso de turno de IA): el 019 se implementó como **panel-ficha único** y el 032
  sigue 📝 en el [GDD 09](../gdd/09-ui-controles.md) (nota de desviación allí).
- **El bloqueo de clics sobre UI** (GDD 09: «el minimapa y el HUD no comen clics del tablero»,
  doc 046): `detectar_clic_tablero` aún no comprueba si el cursor está sobre la UI — con el HUD
  cubriendo parte de la ventana, ese bloqueo es el siguiente paso natural del 019/046.
- **Los textos flotantes** (`EventoSubidaNivel` sin lector, deuda 15 del mapa) y el **minimapa**
  (docs 044–047): nada de eso toca `ui_system`.
- **El clima no lo activa nadie** (mismo pendiente que la batería de `environment_system`): los
  tests fijan `ClimaActual::Lluvia` a mano.

## Relación con el resto

- [GDD 09 — Interfaz, indicadores y controles](../gdd/09-ui-controles.md): contrato de diseño del
  HUD (019 ✅ con nota de desviación; 032 pendiente).
- Doc 019: la guía paso a paso de la que sale este módulo (WIP del humano, plan 069).
- [Mapa de arquitectura ECS](../arquitectura/readme.md): filas de los 2 componentes marcadores y los
  2 sistemas, y los lectores de `TesoreriaJugador`/`ColaIniciativa`/`EntornoBatalla`/`Estadisticas`/
  `PuntosAccion`/`PerfilCombate`/`Experiencia` que engorda la UI.
- [Batería de `game_systems`](bateria-tests-game-systems.md): de donde vienen `ColaIniciativa` y
  `TesoreriaJugador` (la cola que puebla el panel es la misma que consumen movimiento y avance de
  turno).
- [Batería de combate](bateria-tests-combat-system.md): su bloque 7/8 (subida de nivel y
  desbloqueo de rasgos) mueve `Experiencia` y `PerfilCombate.rasgos` — justo los datos que la
  ficha del HUD muestra; el HUD los lee tal cual los deja el combate.