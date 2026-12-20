# Batería de tests de `shop_system.rs` (tienda de campaña)

> **Estado: ✅ implementada - 12 tests** en `shop_system::tests` (de 363 totales del crate).
> Cubren las tres opciones del menú de la victoria —[1] Soldado de Línea, [2] Arquero Explorador y
> [3] Raciones Médicas— con los números del catálogo del doc 029, los modos de fallo (oro
> insuficiente, ejército lleno, tecla ajena, raciones sin oro), la independencia de las opciones
> (el ejército lleno **no** bloquea la curación, GDD 05), la puerta de estado
> `run_if(in_state(Victoria))` con la que se registra el sistema en `main.rs`, la **fusión** del
> recluta con el guardado automático y el reset de la campaña (docs 015/028/029), su conservación
> en el `.ron` y la cadena end-to-end victoria → compra → ENTER → despliegue. Contrato de
> diseño: [GDD 05 - Economía](../gdd/05-economia.md) y
> [doc 029 - Reclutamiento y tienda entre batalla](../Parte2-motor-ia/029-RECLUTAMIENTO-Y-TIENDA-ENTRE-BATALLA.md).
>
> **Regla 1:1**: cada test tiene su figura en la columna «Figura» (verificable con
> [`verificar-1a1.py`](verificar-1a1.py)).

Esta es la batería de la **tienda de campaña** del doc 029: fotografía lo que hace
`procesar_tienda_victoria` (montado en el `Update` de `main.rs` bajo
`run_if(in_state(EstadoPartida::Victoria))`). Entre batallas —mientras el cartel de victoria
muestra el menú— el jugador compra refuerzos con el oro de la campaña: los reclutas entran en
`DatosCampana.reserva_veteranos` con el discriminador `recluta: true`, que el guardado automático y
el reset de la campaña conservan en vez de sobrescribir (decisiones del plan 093). La adaptación
del doc 029 a la API viva del repo: `UnidadGuardada` → `VeteranoGuardado`, `ejercito_reserva` →
`reserva_veteranos`, `iniciativa` → `velocidad` y `Rasgo::Infanteria`/`Rasgo::Distancia` →
`RasgoCombate::InfanteriaLigera`/`RasgoCombate::Distancia`.

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test shop_system::tests                    # toda la batería
cargo test shop_system::tests::digit1            # el test del soldado
cargo test shop_system::tests::nombre            # un test concreto
```

**Ojo**: un test (`el_recluta_sobrevive_al_guardado_junto_a_los_supervivientes`) escribe
`campana_guardad.ron` en la raíz del repo; adquiere el guardián de disco compartido
(`save_system::andamiaje_disco::disco_aislado`, el mismo que usa la batería de `save_system` y
`main::tests`), así que corre en paralelo sin pisar archivos.

## El andamiaje: qué es y por qué existe

Los tests montan un `App` aislado con `MinimalPlugins` (regla del repo: **nunca
`DefaultPlugins`** en tests — abriría ventana y audio). Ocho piezas:

| Pieza | Qué es | Por qué |
|---|---|---|
| `app_tienda()` | `App::new()` + `(MinimalPlugins, StatesPlugin)` + `init_state::<EstadoPartida>()` + `TesoreriaJugador`/`DatosCampana`/`GuardadosDetectados` inicializados + `add_message::<EventoGuardarCampana>()` + `ButtonInput::<KeyCode>::default()` sembrado | El `StatesPlugin` viaja porque la puerta real del sistema es `run_if(Victoria)` (los tests de compra pura registran el sistema sin puerta; la puerta se prueba en su propio test). Sin `add_message` el `MessageWriter`/`MessageReader` panificaría; sin `ButtonInput` no hay teclado que pulsar. |
| `GuardadosDetectados` / `contador_guardados` | Recurso espía que cuenta los `EventoGuardarCampana` del correo, montado detrás del sistema con `.after(...)` | Mismo patrón que las baterías de `save_system` y `battle_end_system`: los tests verifican espías, no logs (en `MinimalPlugins` no hay subscriber y los `info!` se descartan). |
| `pulsar(app, tecla)` | Sustituye el `ButtonInput` entero por uno nuevo y pulsa la tecla | Sin ventana no hay teclado real; cada fase del test empieza con un teclado limpio (nada de pulsaciones fantasma entre fotogramas). |
| `spawn_alido(app, vida_actual, vida_maxima)` | Ficha del **jugador** con los componentes que leen la curación (`Estadisticas` + `PerfilCombate` con `bando_jugador: true`) más `Experiencia` y `EconomiaUnidad` | La curación de las raciones itera `Query<(&mut Estadisticas, &PerfilCombate), With<Unidad>>` filtrando por bando; los cuatro componentes son los que lee el snapshot del guardado. |
| `spawn_enemigo(app, vida_actual, vida_maxima)` | Ficha **enemiga** herida (`bando_jugador: false`) | La curación de la tienda no debe tocar al enemigo: pareja negativa de `spawn_alido`. |
| `vida_de_bando(app, bando)` | Vida actual de la primera unidad de un bando | Afirma curaciones sin depender del orden de spawn. |
| `recluta(nombre)` | `VeteranoGuardado` tal y como lo compra la tienda (90/90 PV, 22/8, rango 1, velocidad 12, `InfanteriaLigera`, **`recluta: true`**) | Semilla de reserva para los tests de fusión (guardado y reset) sin pasar por la compra. |
| `spawn_combatiente(app, bando, es_heroe, vida)` | Ficha completa de combate (`Unidad` + `PerfilCombate` + `Estadisticas` 100 máx + `Experiencia` + `EconomiaUnidad`) | Los cuatro componentes que `limpiar_y_preparar_siguiente_mapa` lee al montar la reserva descansada; `es_heroe` fija el naming canónico («Comandante (Héroe)»). |
| `app_reset_tienda()` | `MinimalPlugins` + `TableroTactico`/`ColaIniciativa`/`EntornoBatalla`/`PreparandoSiguienteMapa` inicializados + `DatosCampana::default()` + `limpiar_y_preparar_siguiente_mapa` en `Update` | El reset no depende del estado (en la app real corre en `OnExit(Victoria)`), así que se ejercita en `Update` sin máquina de estados —mismo patrón que la batería de `battle_end_system`. |
| `OrdenGuardar` / `gatillo_guardar` | Recurso-orden + sistema que escribe el `EventoGuardarCampana` delante de `sistema_guardar_campana` y se elimina a sí mismo | Mismo patrón que `save_system::tests`: el evento no se repite en fotogramas siguientes y el consumidor lo ve en el mismo frame. |
| `app_tienda_completa()` | Espejo del cableado de `main.rs`: tienda y ENTER bajo `run_if(Victoria)` + la cadena `OnExit(Victoria)` (`limpiar → desplegar`, encadenada) con los `Assets` que consume el despliegue | El end-to-end necesita la máquina de estados y la cadena de reset reales; sin `dibujar_tablero_inicial` ni iniciativa porque el despliegue tolera un tablero vacío. |

## Los 12 tests, por bloque

### Bloque 1 — Compras con los números del doc 029

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `digit1_recluta_un_soldado_de_linea_con_sus_stats` | [1] con 150 Oro: descuenta 60, mete «Soldado Recluta» en la reserva con 90/90 PV, 22 daño / 8 defensa, rango 1, velocidad 12, `[InfanteriaLigera]`, `recluta: true`, xp 0 / nivel 0 / fatiga 0 y emite **un** `EventoGuardarCampana` | Fija el catálogo del doc 029 en su sitio canónico: si alguien toca los números del soldado (o olvida el discriminador `recluta`), este test lo nota. El guardado es lo que hace que el recluta sobreviva al `.ron`. | [shop-digit1_recluta_un_soldado_de_linea_con_sus_stats.svg](bateria-tests/shop-digit1_recluta_un_soldado_de_linea_con_sus_stats.svg) |
| `digit2_recluta_un_arquero_explorador_con_sus_stats` | [2] con 100 Oro: descuenta 80, mete «Arquero Recluta» con 70/70 PV, 20 daño / 4 defensa, **rango 2**, velocidad 15, `[Distancia]` y `recluta: true` | La otra mitad del catálogo: el arquero es la unidad de ataque a distancia (rango 2) frente al soldado cuerpo a cuerpo (rango 1). Fija que las dos compras escriben perfiles distintos. | [shop-digit2_recluta_un_arquero_explorador_con_sus_stats.svg](bateria-tests/shop-digit2_recluta_un_arquero_explorador_con_sus_stats.svg) |

### Bloque 2 — Límites y modos de fallo

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `oro_insuficiente_no_recluta_ni_gasta_oro` | Con 50 Oro: [2] (80) y [1] (60) no reclutan a nadie, el oro queda intacto y no se emite ningún guardado | El gate `dinero >= coste` vive **antes** de gastar: sin él, una compra fallida dejaría al jugador sin oro y sin unidad (o peor, con deuda). Pareja del contrato negativo de la casa. | [shop-oro_insuficiente_no_recluta_ni_gasta_oro.svg](bateria-tests/shop-oro_insuficiente_no_recluta_ni_gasta_oro.svg) |
| `ejercito_lleno_bloquea_el_reclutamiento` | Con 5 aliados en el tablero (`MAX_UNIDADES_EJERCITO`): [1] no recluta y el oro (200) no se gasta | El tope del doc 029: el ejército no puede superar las zonas de despliegue. Si el conteo contara doble (supervivientes del tablero + snapshot de reserva), el tope saltaría antes de tiempo —el conteo actual es tablero + **reclutas** (decisión del plan 093). | [shop-ejercito_lleno_bloquea_el_reclutamiento.svg](bateria-tests/shop-ejercito_lleno_bloquea_el_reclutamiento.svg) |
| `el_ejercito_lleno_no_bloquea_la_curacion` | Con 5 aliados heridos (10/100) y 100 Oro: [3] cura a los cinco a 50 PV, cobra 40 y emite guardado | GDD 05: las tres opciones son **independientes** (cadena `if / else-if` por tecla): el ejército lleno bloquea reclutar pero **no** curar. Regresión directa del `return` temprano que traía el WIP. | [shop-el_ejercito_lleno_no_bloquea_la_curacion.svg](bateria-tests/shop-el_ejercito_lleno_no_bloquea_la_curacion.svg) |
| `raciones_sin_oro_no_curan_ni_gastan` | Con 20 Oro (< 40): nadie cura, el oro queda a 20 y la reserva vacía | El gate de la curación con su modo de fallo: sin oro las raciones no existen. Fija que el sistema no cura «gratis» ni descuenta por debajo de cero. | [shop-raciones_sin_oro_no_curan_ni_gastan.svg](bateria-tests/shop-raciones_sin_oro_no_curan_ni_gastan.svg) |
| `otra_tecla_no_compra_nada` | La A y el 4 pulsados: reserva vacía y oro 200 intacto | Evita compras fantasma por teclas con otro uso en la partida (Espacio, WASD…); pareja del `otra_tecla_no_emite_nada` de la batería de `save_system`. | [shop-otra_tecla_no_compra_nada.svg](bateria-tests/shop-otra_tecla_no_compra_nada.svg) |
| `raciones_curan_tablero_y_reserva_con_tope_en_la_vida_maxima` | [3] con 100 Oro: el aliado del tablero cura 20→60, el recluta de la reserva 80→**90** (tope en su vida máxima) y el enemigo **no** cura (20); cobra 40 y emite guardado | Fija el alcance de la curación (tablero **y** reserva), el filtro de bando y el tope `(vida + 40).min(vida_maxima)`: sin tope, una ración podría dejar la vida por encima del máximo y romper el snapshot del guardado. | [shop-raciones_curan_tablero_y_reserva_con_tope_en_la_vida_maxima.svg](bateria-tests/shop-raciones_curan_tablero_y_reserva_con_tope_en_la_vida_maxima.svg) |

### Bloque 3 — Puerta de estado

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `la_tienda_solo_escucha_bajo_run_if_victoria` | En `EnCombate` la pulsación [1] no compra; al transitionar a `Victoria` (teclado limpio entre medias) la misma pulsación recluta | La puerta que `main.rs` pone al sistema (`run_if(in_state(EstadoPartida::Victoria))`): la tienda solo vive entre batallas. Sin esto, una [1] durante el combate compraría tropas fantasma. | [shop-la_tienda_solo_escucha_bajo_run_if_victoria.svg](bateria-tests/shop-la_tienda_solo_escucha_bajo_run_if_victoria.svg) |

### Bloque 4 — Integración con la campaña (fusión, guardado y despliegue)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `el_reset_fusiona_supervivientes_delante_y_reclutas_detras` | Tras `limpiar_y_preparar_siguiente_mapa` con un héroe herido en el tablero y un recluta en reserva: la reserva queda [héroe descansado 70 PV fatiga 0 `recluta: false`, «Arquero Recluta» 90 PV `recluta: true` intacto] | Doc 029 §2.2 + plan 093: el reset **conserva** los reclutas en vez de que el snapshot del tablero los sobrescriba (el bug que traía la cadena de `battle_end_system`). El orden importa: supervivientes delante, reclutas detrás. | [shop-el_reset_fusiona_supervivientes_delante_y_reclutas_detras.svg](bateria-tests/shop-el_reset_fusiona_supervivientes_delante_y_reclutas_detras.svg) |
| `el_recluta_sobrevive_al_guardado_junto_a_los_supervivientes` | Con superviviente en tablero y recluta en reserva, el `EventoGuardarCampana` (el que emite la tienda al comprar) deja la reserva como [superviviente fatiga 1, recluta conservado] **y** el `.ron` contiene «Arquero Recluta» | Regresión del bug del WIP: `sistema_guardar_campana` **sustituía** la reserva por el snapshot de supervivientes, así que el recluta desaparecía del `.ron` en el mismo fotograma de la compra. La fusión `supervivientes ++ reserva.filter(recluta)` lo arregla; el test mira memoria **y** disco. | [shop-el_recluta_sobrevive_al_guardado_junto_a_los_supervivientes.svg](bateria-tests/shop-el_recluta_sobrevive_al_guardado_junto_a_los_supervivientes.svg) |
| `end_to_end_victoria_compra_enter_y_el_recluta_se_despliega` | Cadena completa sobre el cableado de `main.rs`: victoria → [1] compra (oro 100→40) → ENTER → la cadena `OnExit(Victoria)` despliega al héroe descansado (70 PV) **y** al recluta (90 PV) en el mapa nuevo; la reserva queda **consumida** | Cierra el bucle entero del doc 029: comprar solo tiene sentido si el recluta llega al tablero de la siguiente batalla. Fija además la invariante del plan 093 «el despliegue consume la reserva» (sin consumo, el recluta volvería a la reserva en la siguiente victoria y se duplicaría). | [shop-end_to_end_victoria_compra_enter_y_el_recluta_se_despliega.svg](bateria-tests/shop-end_to_end_victoria_compra_enter_y_el_recluta_se_despliega.svg) |

## Qué NO cubre todavía

- **El F9 bloqueado en `Victoria`**: vive en `detectar_input_guardado` (`save_system.rs`), no en
  la tienda; se fija en la [batería de `save_system`](bateria-tests-save-system.md)
  (`f9_en_victoria_esta_deshabilitado`). Aquí solo se prueba la puerta de la tienda.
- **La tienda con el guardado automático montado a la vez**: la compra emite `EventoGuardarCampana`
  y el guardado lo consume en el fotograma siguiente (o el mismo, según el orden del schedule);
  cada pieza se prueba por separado (compra → espía aquí, guardado → batería de `save_system` +
  `el_recluta_sobrevive…`) pero no la carrera tienda-vs-guardado en una app con ambos sistemas.
- **El oro de la victoria (+100)**: lo fija la recompensa en `verificar_fin_batalla`
  ([batería de `battle_end_system`](bateria-tests-battle-end-system.md)); los tests de la tienda
  fijan el oro a mano para aislar la compra.
- **La elevación/terreno del despliegue** de los reclutas: el end-to-end monta el despliegue sobre
  un tablero vacío (sin `dibujar_tablero_inicial`); la elevación la cubre la batería de `save_system`
  (`sin_archivo_despliega_la_escuadra_base`: `(0,1)` = Montana → héroe en Colina).
- **La tienda en `Derrota`**: la puerta `run_if(Victoria)` la excluye por diseño (la salida de la
  derrota es F9); no hay test negativo explícito porque la puerta es la misma que ya se prueba en
  `EnCombate`.

## Relación con el resto

- [GDD 05 - Economía](../gdd/05-economia.md): contrato de diseño de la tienda (catálogo, tope de
  ejército, raciones con tope de vida).
- Doc 029: la guía paso a paso de la que sale el módulo (adaptada a la API viva del repo:
  `VeteranoGuardado`, `velocidad`, `RasgoCombate`, `reserva_veteranos`).
- [Batería de `save_system`](bateria-tests-save-system.md): de donde viene el patrón de teclado
  simulado (`pulsar`), el guardián de disco (`disco_aislado`), la fusión del guardado
  (`sistema_guardar_campana`) y el despliegue de la reserva (`desplegar_reserva_en_tablero`, 5
  zonas).
- [Batería de `battle_end_system`](bateria-tests-battle-end-system.md): el cartel de victoria es el
  menú de la tienda (doc 029 §2.1) y su reset (`limpiar_y_preparar_siguiente_mapa`) funde los
  reclutas detrás de los supervivientes descansados (doc 029 §2.2).
- [Batería de `main`](bateria-tests-main.md): el cableado real (`run_if(Victoria)` + cadena
  `OnExit(Victoria)`) que el end-to-end espeja.