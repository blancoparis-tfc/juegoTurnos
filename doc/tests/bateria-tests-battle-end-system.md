# Batería de tests de `battle_end_system.rs` (victoria/derrota)

> **Estado: ✅ implementada — 14 tests** en `battle_end_system::tests` (de 344 totales del crate), en 4 bloques: la **resolución de la batalla** (`verificar_fin_batalla`, Update, 6 tests: victoria con su pago de +100 de oro y avance de campaña, derrota sin premio, las dos puertas «sin bajas» y «quedan vivos los dos bandos»), el **ciclo de vida del cartel** (`mostrar_cartel_resultado` / `limpiar_cartel_resultado`, OnEnter/OnExit, 4 tests: los dos títulos exactos, la ausencia de cartel en `EnCombate` y el despawn al salir) y la **transición con teclas** (`procesar_siguiente_batalla`, Update bajo `run_if(Victoria)`, 2 tests: ENTER devuelve a `EnCombate` solo tras la victoria) más la **congelación del tablero** fuera de `EnCombate` (2 tests: el Espacio emite `EventoFinTurno` dentro y no fuera). Plan 089, spec del [doc 027](../Parte2-motor-ia/027-CONDICIONES-DE-VICTORIA-Y-DERROTA.md).

> **Regla 1:1**: cada test tiene su figura en la columna «Figura» (verificable con
> [`verificar-1a1.py`](verificar-1a1.py)).

Esta es la batería del **fin de batalla**: documenta la máquina de estados `EstadoPartida`
(`EnCombate` / `Victoria` / `Derrota`, doc 027 §1) y sus tres sistemas reactivos —la resolución
que observa las bajas con `RemovedComponents<Unidad>` (§2), el cartel de resultado que se pinta al
entrar y se limpia al salir de los estados finales (§3) y el salto con ENTER bajo `Victoria` (§4)—.
El cableado completo (los seis sistemas del tablero congelados con `run_if(EnCombate)` y el F9 que
devuelve a `EnCombate` desde `save_system`) vive en `main.rs` y se verifica end-to-end en la
[batería de `main`](bateria-tests-main.md).

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test battle_end_system           # solo esta batería
cargo test                             # el crate entero (344 tests)
```

## El andamiaje: qué es y por qué existe

Los tests montan un `App` aislado con `MinimalPlugins` (regla del repo: **nunca
`DefaultPlugins`** en tests — abriría ventana y audio). Siete piezas:

| Pieza | Qué es | Por qué |
|---|---|---|
| `app_battle_end()` | `App::new() + (MinimalPlugins, StatesPlugin)` + `init_state::<EstadoPartida>()` + el mensaje `EventoGuardarCampana` + los recursos `TesoreriaJugador` (a 0) y `DatosCampana { nivel_mapa_actual: 1, .. }` + `ButtonInput::<KeyCode>::default()` sembrado + los cuatro sistemas del doc 027 en sus schedules (Update con `verificar_fin_batalla` → `contador_guardados.after(...)` → `procesar_siguiente_batalla.run_if(Victoria)`; `OnEnter(Victoria\|Derrota)` y `OnExit(Victoria\|Derrota)` con el cartel) + el espía | `MinimalPlugins` **no trae la máquina de estados**: sin `StatesPlugin` e `init_state`, `init_state` pankea «The `StateTransition` schedule is missing». El `ButtonInput` a mano simula el teclado de una app sin ventana. `nivel_mapa_actual: 1` porque las aserciones hablan de campaña desde el mapa 1 (el `Default` arrancaría en 0). |
| `spawn_ficha(app, bando)` | Ficha de prueba con `Unidad` + `PerfilCombate { 10, 5, 1, [], bando }` | El conteo de vivos de `verificar_fin_batalla` itera `Query<&PerfilCombate, With<Unidad>>`, así que las fichas necesitan su perfil. `PerfilCombate` **no deriva `Default`**: se construye a mano con valores neutros. |
| `vivos(app, bando)` / `oro(app)` / `estado_actual(app)` / `guardados(app)` | Lectores de las cuatro magnitudes que afirman los tests: vivos por bando (la misma query que el sistema), dinero, estado actual y guardados detectados | Afirmaciones cortas y simétricas: victoria paga 100, derrota 0; estado y campaña se leen siempre por su recurso canónico. |
| `titulos_cartel(app)` | Los textos `Text` del mundo (en estos tests los únicos `Text` son los del cartel: título y subtítulo) | Permite afirmar los títulos exactos sin acoplarse a la jerarquía de nodos del cartel. |
| `pulsar(app, tecla)` | Inserta `ButtonInput::<KeyCode>::default()` y le hace `.press(tecla)` | Mismo patrón que `save_system::tests::pulsar`: sin ventana no hay teclado real, la pulsación se siembra en el recurso. |
| `matar_y_transicionar(app, entidad)` | `despawn` de la ficha + **dos** `app.update()` | Hecho empírico de Bevy 0.20 (verificado en esta sesión): las transiciones de estado se aplican «cada fotograma después de PreUpdate», así que un `NextState` escrito en Update se materializa —OnEnter/OnExit incluidos— en el update **siguiente**. Un solo update dejaría el estado viejo. |
| `app_congelacion()` | `app_battle_end()` + `add_message::<EventoFinTurno>()` + `init_resource::<FinsDeTurnoDetectados>()` + `detectar_input_fin_turno.run_if(in_state(EnCombate))` con su espía detrás | Espeja la puerta que `main.rs` pone al input de fin de turno del tablero: los dos últimos tests afirman que la congelación existe (Espacio no emite fuera de `EnCombate`) y que dentro no rompe nada. |

## Los 14 tests

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `la_muerte_del_ultimo_enemigo_declara_la_victoria` | Muere el último enemigo (`RemovedComponents<Unidad>` con bajas, `enemigos_vivos == 0`): el estado pasa de `EnCombate` a `Victoria` | Es la puerta de entrada de todo el doc 027: sin esta transición no hay cartel, ni pago, ni salto de mapa. Fija que la resolución es **reactiva** (observa bajas, no sondea cada fotograma) y que el conteo de vivos usa la misma query que el combate. | [battle-end-la_muerte_del_ultimo_enemigo_declara_la_victoria.svg](bateria-tests/battle-end-la_muerte_del_ultimo_enemigo_declara_la_victoria.svg) |
| `la_victoria_paga_cien_oro_y_sube_un_nivel_de_campana` | La victoria paga **+100** de oro (`TesoreriaJugador.dinero`) y avanza la campaña de mapa **1 → 2** (`DatosCampana.nivel_mapa_actual`) | Fija los números de diseño del GDD 08 (recompensa de victoria) en su sitio canónico: si alguien toca la recompensa o el avance de mapa, este test lo nota. La derrota simétrica (sin pago) la fija el test siguiente. | [battle-end-la_victoria_paga_cien_oro_y_sube_un_nivel_de_campana.svg](bateria-tests/battle-end-la_victoria_paga_cien_oro_y_sube_un_nivel_de_campana.svg) |
| `la_victoria_emite_un_solo_evento_de_guardado_de_campana` | La victoria escribe **exactamente un** `EventoGuardarCampana` (espía `GuardadosDetectados`), también tras un fotograma extra sin bajas | El guardado automático de campaña se emite una vez por victoria, no una vez por fotograma: el espía cuenta y el test actualiza de más para cazar duplicados. Sin esto, el `.ron` se reescribiría cada frame durante la victoria. | [battle-end-la_victoria_emite_un_solo_evento_de_guardado_de_campana.svg](bateria-tests/battle-end-la_victoria_emite_un_solo_evento_de_guardado_de_campana.svg) |
| `la_muerte_del_ultimo_aliado_declara_la_derrota_sin_premio` | Muere el último aliado: estado `Derrota`, oro **0** y campaña **sin avanzar** (mapa 1) | La derrota es la cara simétrica de la victoria y **no paga nada**: fija que el pago y el avance de mapa viven solo en la rama de victoria. La traza 💀 del sistema acompaña al `NextState(Derrota)`. | [battle-end-la_muerte_del_ultimo_aliado_declara_la_derrota_sin_premio.svg](bateria-tests/battle-end-la_muerte_del_ultimo_aliado_declara_la_derrota_sin_premio.svg) |
| `sin_bajas_el_sistema_no_toca_nada` | Sin bajas (`RemovedComponents` vacío): dos fotogramas y el estado sigue `EnCombate`, oro 0 y guardados 0 | Guarda la puerta temprana del sistema (`if bajas.is_empty() { return; }`): sin ella, el conteo de vivos correría cada frame y —peor— una campaña ya ganada podría reevaluarse. | [battle-end-sin_bajas_el_sistema_no_toca_nada.svg](bateria-tests/battle-end-sin_bajas_el_sistema_no_toca_nada.svg) |
| `si_quedan_vivos_de_ambos_bandos_no_hay_fin_de_batalla` | 2 aliados + 2 enemigos; muere **uno** de los enemigos: queda 1 vivo, estado `EnCombate` y oro 0 | Fija que la batalla termina solo con un bando **aniquilado**, no con bajas parciales: es la puerta «quedan vivos los dos bandos» del doc 027 §2. | [battle-end-si_quedan_vivos_de_ambos_bandos_no_hay_fin_de_batalla.svg](bateria-tests/battle-end-si_quedan_vivos_de_ambos_bandos_no_hay_fin_de_batalla.svg) |
| `la_victoria_pinta_un_cartel_con_su_titulo` | Al entrar en `Victoria`, `mostrar_cartel_resultado` pinta el cartel con el título exacto «¡VICTORIA EN BATALLA!» y el subtítulo que menciona **[ENTER]** | Fija el contrato de UI del doc 027 §3: título y tecla de salida son texto de diseño, no adorno. El cartel nace con `CartelFinBatalla` + `Node` centrado + los dos `Text` (38 px y 18 px). | [battle-end-la_victoria_pinta_un_cartel_con_su_titulo.svg](bateria-tests/battle-end-la_victoria_pinta_un_cartel_con_su_titulo.svg) |
| `la_derrota_pinta_un_cartel_con_su_titulo` | Al entrar en `Derrota`, el cartel lleva el título exacto «DERROTA TÁCTICA» y ofrece **[F9]** para cargar la última partida | La derrota también pinta cartel —con su tecla de salida—: fija que el cartel no es exclusivo de la victoria y que la ruta de salida de la derrota es la carga (F9), no ENTER. | [battle-end-la_derrota_pinta_un_cartel_con_su_titulo.svg](bateria-tests/battle-end-la_derrota_pinta_un_cartel_con_su_titulo.svg) |
| `en_combate_no_hay_cartel` | En `EnCombate` hay **0** entidades `CartelFinBatalla` | Guarda la rama `EnCombate => return` de `mostrar_cartel_resultado`: el cartel no debe colarse en el tablero vivo (además, en producción el sistema solo corre en OnEnter de los estados finales). | [battle-end-en_combate_no_hay_cartel.svg](bateria-tests/battle-end-en_combate_no_hay_cartel.svg) |
| `limpiar_cartel_resultado_despawnea_el_cartel_al_salir` | Con el cartel pintado (1 entidad), salir de `Victoria` a `EnCombate` deja **0** entidades `CartelFinBatalla` | Fija el par OnEnter/OnExit del doc 027 §3: el cartel se limpia en la transición de salida, no se queda flotando sobre el tablero renovado. | [battle-end-limpiar_cartel_resultado_despawnea_el_cartel_al_salir.svg](bateria-tests/battle-end-limpiar_cartel_resultado_despawnea_el_cartel_al_salir.svg) |
| `enter_en_victoria_vuelve_a_en_combate` | Puesto el estado en `Victoria`, una pulsación de ENTER hace que `procesar_siguiente_batalla` (bajo `run_if(Victoria)`) escriba `NextState(EnCombate)`; dos fotogramas después el estado es `EnCombate` y el cartel ha sido limpiado | Fija el salto §4 del doc 027: ENTER es la salida de la victoria. El respawn **procedural** del tablero al desplegar es territorio del doc 028 (fuera de alcance, apuntado en el plan 089). | [battle-end-enter_en_victoria_vuelve_a_en_combate.svg](bateria-tests/battle-end-enter_en_victoria_vuelve_a_en_combate.svg) |
| `enter_en_derrota_no_hace_nada` | En `Derrota`, ENTER **no** cambia el estado (sigue `Derrota`) | Fija que la puerta `run_if(Victoria)` excluye la derrota: el jugador no puede «saltarse» la derrota con ENTER —debe cargar con F9 (`sistema_cargar_campana` devuelve a `EnCombate`, plan 089). | [battle-end-enter_en_derrota_no_hace_nada.svg](bateria-tests/battle-end-enter_en_derrota_no_hace_nada.svg) |
| `dentro_de_en_combate_espacio_emite_fin_de_turno` | En `EnCombate`, Espacio pasa por `detectar_input_fin_turno.run_if(EnCombate)` y el espía `FinsDeTurnoDetectados` cuenta **1** `EventoFinTurno` | Mitad positiva de la congelación: la puerta que `main.rs` pone al input del tablero no rompe el flujo normal de turnos. | [battle-end-dentro_de_en_combate_espacio_emite_fin_de_turno.svg](bateria-tests/battle-end-dentro_de_en_combate_espacio_emite_fin_de_turno.svg) |
| `fuera_de_en_combate_espacio_no_emite_fin_de_turno` | Tras la victoria (estado `Victoria`), Espacio **no** llega al correo: el espía cuenta **0** | Mitad negativa: el tablero está congelado fuera de `EnCombate` —mismo `run_if` que los seis sistemas de juego de `main.rs`. Sin esto, un Espacio durante el cartel avanzaría la cola de iniciativa fantasma. | [battle-end-fuera_de_en_combate_espacio_no_emite_fin_de_turno.svg](bateria-tests/battle-end-fuera_de_en_combate_espacio_no_emite_fin_de_turno.svg) |

![la_muerte_del_ultimo_enemigo_declara_la_victoria](bateria-tests/battle-end-la_muerte_del_ultimo_enemigo_declara_la_victoria.svg)

*`la_muerte_del_ultimo_enemigo_declara_la_victoria`: muere el último enemigo → `RemovedComponents<Unidad>` no vacío → conteo de vivos (`Query<&PerfilCombate, With<Unidad>>`) → `enemigos_vivos == 0` → `NextState(Victoria)`. La resolución es reactiva: solo se evalúa cuando hay una baja acabada de despawnear.*

![la_victoria_paga_cien_oro_y_sube_un_nivel_de_campana](bateria-tests/battle-end-la_victoria_paga_cien_oro_y_sube_un_nivel_de_campana.svg)

*`la_victoria_paga_cien_oro_y_sube_un_nivel_de_campana`: la rama de victoria paga +100 de oro (0 → 100) y avanza la campaña (mapa 1 → 2); la traza 🏆 del sistema anuncia recompensa y mapa desbloqueado.*

![la_victoria_emite_un_solo_evento_de_guardado_de_campana](bateria-tests/battle-end-la_victoria_emite_un_solo_evento_de_guardado_de_campana.svg)

*`la_victoria_emite_un_solo_evento_de_guardado_de_campana`: el guardado automático viaja por `EventoGuardarCampana` una sola vez —el espía cuenta 1 incluso tras un fotograma extra sin bajas nuevas.*

![la_muerte_del_ultimo_aliado_declara_la_derrota_sin_premio](bateria-tests/battle-end-la_muerte_del_ultimo_aliado_declara_la_derrota_sin_premio.svg)

*`la_muerte_del_ultimo_aliado_declara_la_derrota_sin_premio`: muere el último aliado → `Derrota`; oro 0 y mapa 1 intactos: el pago y el avance de campaña viven solo en la rama de victoria.*

![sin_bajas_el_sistema_no_toca_nada](bateria-tests/battle-end-sin_bajas_el_sistema_no_toca_nada.svg)

*`sin_bajas_el_sistema_no_toca_nada`: `RemovedComponents` vacío → salida temprana; dos fotogramas sin tocar estado, oro ni guardados.*

![si_quedan_vivos_de_ambos_bandos_no_hay_fin_de_batalla](bateria-tests/battle-end-si_quedan_vivos_de_ambos_bandos_no_hay_fin_de_batalla.svg)

*`si_quedan_vivos_de_ambos_bandos_no_hay_fin_de_batalla`: 2 aliados + 2 enemigos; cae uno de los enemigos pero queda 1 vivo → la batalla continúa en `EnCombate`.*

![la_victoria_pinta_un_cartel_con_su_titulo](bateria-tests/battle-end-la_victoria_pinta_un_cartel_con_su_titulo.svg)

*`la_victoria_pinta_un_cartel_con_su_titulo`: OnEnter(Victoria) spawnea el cartel centrado —título «¡VICTORIA EN BATALLA!» (38 px, ámbar) y subtítulo con la recompensa y [ENTER] (18 px, blanco)— sobre fondo verde oscuro semitransparente.*

![la_derrota_pinta_un_cartel_con_su_titulo](bateria-tests/battle-end-la_derrota_pinta_un_cartel_con_su_titulo.svg)

*`la_derrota_pinta_un_cartel_con_su_titulo`: OnEnter(Derrota) pinta «DERROTA TÁCTICA» (38 px, rojo) y el subtítulo que ofrece [F9] para cargar la última partida guardada.*

![en_combate_no_hay_cartel](bateria-tests/battle-end-en_combate_no_hay_cartel.svg)

*`en_combate_no_hay_cartel`: en `EnCombate` hay 0 entidades `CartelFinBatalla` —el cartel no se cuela en el tablero vivo.*

![limpiar_cartel_resultado_despawnea_el_cartel_al_salir](bateria-tests/battle-end-limpiar_cartel_resultado_despawnea_el_cartel_al_salir.svg)

*`limpiar_cartel_resultado_despawnea_el_cartel_al_salir`: salir de `Victoria` dispara OnExit(Victoria) → `limpiar_cartel_resultado` despawnea el cartel (1 → 0) y el estado vuelve a `EnCombate`.*

![enter_en_victoria_vuelve_a_en_combate](bateria-tests/battle-end-enter_en_victoria_vuelve_a_en_combate.svg)

*`enter_en_victoria_vuelve_a_en_combate`: ENTER bajo `run_if(Victoria)` → `procesar_siguiente_batalla` escribe `NextState(EnCombate)` → la transición se aplica al fotograma siguiente (OnExit limpia el cartel). El respawn procedural del tablero es del doc 028.*

![enter_en_derrota_no_hace_nada](bateria-tests/battle-end-enter_en_derrota_no_hace_nada.svg)

*`enter_en_derrota_no_hace_nada`: en `Derrota` la puerta `run_if(Victoria)` deja pasar a nadie —ENTER no desbloquea nada; la salida de la derrota es F9 (cargar campaña).*

![dentro_de_en_combate_espacio_emite_fin_de_turno](bateria-tests/battle-end-dentro_de_en_combate_espacio_emite_fin_de_turno.svg)

*`dentro_de_en_combate_espacio_emite_fin_de_turno`: en `EnCombate` el Espacio pasa la puerta `run_if(EnCombate)` de `detectar_input_fin_turno` y el espía cuenta 1 `EventoFinTurno`.*

![fuera_de_en_combate_espacio_no_emite_fin_de_turno](bateria-tests/battle-end-fuera_de_en_combate_espacio_no_emite_fin_de_turno.svg)

*`fuera_de_en_combate_espacio_no_emite_fin_de_turno`: en `Victoria` la misma puerta bloquea el Espacio → 0 `EventoFinTurno`: el tablero está congelado mientras dura el cartel.*

## Decisiones de andamiaje

- **Dos `update()` por transición**: hecho empírico de Bevy 0.20 (verificado con bevy-manual en
  esta sesión): el schedule `StateTransition` corre «cada fotograma después de PreUpdate», así que
  un `NextState` escrito en Update se materializa —con OnEnter/OnExit incluidos— en el update
  siguiente. El helper `matar_y_transicionar` encapsula el par.
- **`StatesPlugin` a mano**: `MinimalPlugins` no instala la máquina de estados; sin él,
  `init_state::<EstadoPartida>()` pankea «The `StateTransition` schedule is missing». Mismo patrón
  que el andamiaje de `save_system` tras el F9 del plan 089.
- **`ButtonInput` sembrado, no ventana**: las pulsaciones (ENTER, Espacio) se insertan como
  `ButtonInput::<KeyCode>::default()` + `.press(tecla)` —mismo patrón que
  `save_system::tests::pulsar`. La app de test no tiene ventana ni input real.
- **`DatosCampana { nivel_mapa_actual: 1, .. }`**: el `Default` arranca en 0; las aserciones de
  campaña asumen «desde el mapa 1» (en producción lo pone el archivo guardado o el despliegue
  base).
- **Espías, no logs**: `GuardadosDetectados` y `FinsDeTurnoDetectados` cuentan los mensajes del
  correo (patrón de la casa: en tests con `MinimalPlugins` no hay subscriber y los `info!` se
  descartan —los tests verifican espías, no trazas).
- **El F9 de la derrota se prueba en `save_system`**: `sistema_cargar_campana` recibe
  `ResMut<NextState<EstadoPartida>>` y lo deja en `EnCombate` al restaurar; su batería
  (`save_system`) monta `StatesPlugin` + `init_state` por ese parámetro. Aquí solo se fija que
  ENTER **no** es la salida de la derrota.