# La economía de ronda: un evento, un cobro

> **Las cifras canónicas viven en el [GDD 05 — Economía](../../gdd/05-economia.md)** (y la hambruna
> pendiente, en el [GDD 12](../../gdd/12-futuro.md)). Esta página explica la maquinaria: por qué la
> economía **no corre por frame**, qué cobra cada cierre de ronda y por qué la bancarrota de hoy es
> un recorte sin mecánica. Comprobado contra `src/game_systems.rs` (2026-12-08).

![cierre de ronda y los cinco cobros del evento](assets/economia-de-ronda/ciclo-economia-de-ronda.svg)

## La idea en tres frases

1. La economía del juego es **reactiva**: `sistema_economia_ronda` solo hace algo cuando llega un
   `EventoFinRondaGlobal`, y cada evento cobra **una** ronda. No hay flag de «ronda activa», no hay
   temporizador, no hay `Update` mirando la tesorería cada fotograma.
2. Un cobro son cinco pasos en un único sistema: mantenimiento de los no-héroes, ingresos simulados
   de casas, balance en la tesorería, recorte por bancarrota y **reset de PA** — la recarga viaja
   dentro del mismo evento, así que cerrar ronda es un acto atómico.
3. La bancarrota **no mata a nadie**: si el balance deja la tesorería en negativo, el dinero se
   recorta a 0 y salta un aviso de «Hambruna» que hoy es huérfano — la penalidad que promete es una
   decisión abierta del [GDD 12](../../gdd/12-futuro.md).

## La cadena que dispara el cobro

El evento no aparece por arte de magia: es la última pieza del ciclo de turno (ver
[readme de la carpeta](readme.md) y [cola-de-iniciativa.md](cola-de-iniciativa.md)):

| Eslabón | Sistema | Qué hace |
|---|---|---|
| teclado → mensaje | `detectar_input_fin_turno` | `Espacio` escribe `EventoFinTurno` |
| mensaje → índice | `gestionar_avance_turno` | `indice_actual += 1`; si la cola se agotó, la reinicia a 0 y escribe `EventoFinRondaGlobal` |
| mensaje → cobro | `sistema_economia_ronda` | lector **único** del evento: ejecuta los cinco pasos de abajo |

Dos mensajes, dos saltos: `EventoFinTurno` avanza el reloj, `EventoFinRondaGlobal` cobra la ronda.
Separarlos deja la puerta abierta a que el futuro entienda el cierre de ronda sin teclado (la IA del
023 podrá emitir `EventoFinTurno` ella misma, y el cobro no cambia).

## Los cinco pasos, en el orden del código

```rust
// game_systems.rs — sistema_economia_ronda (resumen)
for _ in eventos_fin_ronda.read() {
    // 1. mantenimiento: solo los que NO son héroe
    // 2. ingresos simulados: 3 casas × 10 = 30
    // 3. tesoreria.dinero += ingresos - mantenimiento   (traza 💰)
    // 4. si dinero < 0 → dinero = 0                     (aviso «Hambruna»)
    // 5. pa.actuales = pa.maximos para todas las unidades
}
```

Matices que importan:

- **El héroe está exento** (`es_heroe = true`, coste 0): el mantenimiento es el precio de mantener
  *tropas*, no al protagonist. Con el roster de hoy (un soldado de coste 10 contra ingresos 30) el
  balance es **+20 por ronda** — la bancarrota es inalcanzable con dos unidades.
- **Los ingresos son mentira consciente**: `let ingresos_casas = 30;` está *hardcodeado* con un
  comentario que lo admite («luego vendrá del tablero»). El diseño objetivo los lee de las casas del
  mapa (GDD 05); el código actual solo fija la forma del cálculo.
- **El reset de PA vive aquí, no en otro sistema**: cerrar ronda recarga a todos. Si algún día la
  recarga necesitara condiciones (formato, clima…), el sitio natural para cambiarla es este bucle.

## Por qué por evento y no por frame

Un `Update` que cobrara «la ronda» cada fotograma necesitaría un estado que recuerde *cuándo*
tocaba cobrar (bandera, contador, índice de ronda) y sería fácil de cobrar dos veces — o de cero.
Con un mensaje pasa lo contrario, y Bevy lo regala:

- **`MessageReader` no repite lecturas**: cada evento se consume una sola vez (el cursor vive en el
  parámetro, ver [cadena-de-mensajes.md](../sistema_combate/cadena-de-mensajes.md)). Pagar dos veces
  la misma ronda exige escribir el mensaje dos veces.
- **Los tests son triviales**: no hay que simular fotogramas ni teclas — `app.world_mut().write_message(EventoFinRondaGlobal)`
  y se comprueba la tesorería. El bloque 4 de la
  [batería de `game_systems`](../../tests/bateria-tests-game-systems.md) fija exactamente eso:
  cobro, ingresos, recorte de la bancarrota y que la economía **no** actúa sin evento.
- **El orden es auditable**: el cobro depende de `gestionar_avance_turno`, no de un flag global que
  cualquiera pueda poner a `true`.

## La bancarrota: recorte sin mecánica

El paso 4 es un `if` honesto con su futuro delante:

```rust
if tesoreria.dinero < 0 {
    tesoreria.dinero = 0;
    tracing::warn!("⚠️ ¡BANCARROTA! Las unidades sufren penalización por Hambruna.");
}
```

El aviso promete una penalidad por hambruna que **no existe en el código** (ningún sistema lee
después del dinero para castigar a las unidades). El predecesor del GDD fijaba −50 % de daño y
velocidad; el [GDD 12](../../gdd/12-futuro.md) lo marca como 💡 decisión pendiente. Hasta entonces,
declararse en bancarrota solo cuesta el oro: se recorta a 0 y la ronda sigue. Es el patrón *centinela*: el
aviso nace antes que la mecánica, y los tests fijan el recorte, no la hambruna.

## Qué NO cubre esta página

- Las cifras (costes por unidad, precios de tienda, +100 por victoria): [GDD 05](../../gdd/05-economia.md).
- El oro **entre** batallas (tienda, victoria, exploración): GDD 05 y sus pasos 027/029/045 — nada
  de eso existe en `src/` todavía.
- Los ingresos reales del tablero (casas): diseño 💡 del GDD 05; hoy son 30 fijos.

## Relacionado

- El reloj que dispara el cierre: [readme de turnos](readme.md) y
  [cola-de-iniciativa.md](cola-de-iniciativa.md).
- Por qué los lectores no repiten mensajes: [cadena-de-mensajes.md](../sistema_combate/cadena-de-mensajes.md).
- Pruebas: bloque 4 de la [batería de `game_systems`](../../tests/bateria-tests-game-systems.md)
  (`la_economia_no_actua_sin_fin_de_ronda`, `la_bancarrota_recorta_las_deudas_a_cero` y compañía).
- Cifras: [GDD 05 — Economía](../../gdd/05-economia.md); hambruna pendiente:
  [GDD 12 — Futuro](../../gdd/12-futuro.md).