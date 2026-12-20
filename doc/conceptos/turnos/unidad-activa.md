# La unidad activa: un rol que la cola señala, no un componente que la unidad lleva

> Concepto. Explica qué es exactamente la «unidad activa» en este juego —spoiler: no es un
> componente ni un estado de la ficha, sino **la entidad que `ColaIniciativa.indice_actual`
> señala en este fotograma**—, quiénes leen ese rol para actuar, cómo rota de una unidad a la
> siguiente y cuánto presupuesto tiene mientras dura. Complementa a
> [cola-de-iniciativa.md](cola-de-iniciativa.md) (la cola como recurso con referencias) y las
> cifras canónicas viven en el [GDD 02](../../gdd/02-turnos.md) y el [GDD 03](../../gdd/03-combate.md).

## 1. El rol es una posición, no un componente

Busca en el código un `UnidadActiva` o un marker «es la activa»: no existe. El rol se define así:

```rust
// src/game_systems.rs:187 (dentro de sistema_movimiento_tactico)
let entidad_activa = cola.orden_unidades[cola.indice_actual];
```

Cualquier sistema que necesite saber quién actúa vuelve a la cola y hace la misma pregunta. La
consecuencia de que sea una **posición**: la activa puede ser una entidad muerta (un fantasma, §3
de la página de la cola) sin que nadie se dé cuenta hasta que intenta actuar, y cambiar de activa
es un `indice_actual += 1`, no un spawn ni un despawn.

![la cola señala al rol y los cinco consumidores que preguntan por él](assets/unidad-activa/el-rol-lo-lee-quien.svg)

## 2. Quién lee el rol (y qué desbloquea)

Cinco consumidores leen `orden_unidades[indice_actual]` en el código commiteado:

| Consumidor | Lectura | Qué desbloquea para la activa |
|---|---|---|
| `sistema_movimiento_tactico` (`game_systems.rs:147`) | indexado directo `:187` + barrio de la query `:194-208` | mover (`CASO B`, ruta A* que paga coste en PA `:264-272`) y atacar (`CASO A`: enemigo en destino dentro del rango efectivo y con ≥1 PA → `EventoAtaque { atacante: entidad_activa }` `:233-251`) |
| `ai_system` (`ai_system.rs:73`) | `.get(indice_actual)` — fantasma-seguro | los enemigos mueven **sólo cuando su rol cae sobre ellos**; emiten su fin de turno al agotar opciones/PA (`:104/125/164/221`) |
| `actualizar_indicadores_rango` (`render_system.rs:205`, lectura `:252`) | indexado directo | los anillos cian de movimiento se pintan alrededor de **la activa** y en cero con 0 PA (GDD 09) |
| panel de ficha (`ui_system.rs:111-112`) | `.get()` + `if let Ok` | la ficha de abajo-izquierda muestra estadísticas y PA **de la activa**; una activa inválida no rompe el panel (test `:362`) |
| `procesar_habilidad_especial` (`skill_system.rs:34`) | indexado directo `:64` + `get()` fantasma-seguro de la query `:69` | `H` (≥2 PA) desbloquea el poder del rasgo de la activa: Flecha Perforante o Vendaje de Campo ([habilidades-especiales.md](../sistema_combate/habilidades-especiales.md), plan 098) |

Tres patrones de lectura conviven a propósito: `.get()` y `if let Ok` (IA y UI, toleran el
fantasma), y barrio + `else { continue }` (movimiento, tolera el fantasma saltando el turno). El
coste compartido: cuando la activa es un fantasma, el rol **no se corrige solo** — eso es trabajo
de `limpiar_cola_iniciativa` (011), explicado en [cola-de-iniciativa.md](cola-de-iniciativa.md).

Otro detalle que sorprende a quien llega del ratón: **el clic no elige quién se mueve**. El doc
comment de `:124-127` lo dice sin ambages: pulsas sobre una casilla y se mueve la activa; si
pulsa «sin ser tu turno» (en términos de la IA, cuando el rol cae sobre un enemigo), se mueve la
activa igualmente.

## 3. Cómo rota el rol

![Espacio y la IA emiten el fin de turno; gestionar_avance_turno corre el índice y cierra la ronda al final](assets/unidad-activa/como-rota-el-rol.svg)

- **Fin de turno humano**: `Espacio` (`detectar_input_fin_turno`, `game_systems.rs:346-353`) emite
  `EventoFinTurno`. No exige 0 PA: puedes terminar el turno con PA sin gastar (decisión de diseño).
- **Fin de turno de la IA**: el enemigo emite `EventoFinTurno` cuando ya no tiene objetivos vivos
  o se le acabó el presupuesto útil (`ai_system.rs:104/125/164/221`); un test regula que sea
  **uno solo por activación** (`ai_system.rs:825`).
- **Avance**: `gestionar_avance_turno` (`:358`) hace `indice_actual += 1` por cada evento; al
  pasarse del final resetea a 0 y emite `EventoFinRondaGlobal` (economía + recarga de PA,
  [`economia-de-ronda.md`](economia-de-ronda.md)).
- **Ajustes del rodaje**: si una unidad muere antes de que le toque, la purga (011) corre la lista
  y el índice según dónde estaba la víctima; si muere **la activa**, el rol cae sobre la
  siguiente unidad viva o, si era la última, la ronda cierra. Los dos modos de romperse y la
  geometría de la purga están en [cola-de-iniciativa.md](cola-de-iniciativa.md) §§2-3.

## 4. El presupuesto del turno

![Dos PA por ronda y sus usos: mover paga el coste A*, atacar cuesta 1, y hay movimientos gratis](assets/unidad-activa/el-presupuesto-de-la-activa.svg)

Mientras el rol señala a una unidad, tiene **2 PA** (GDD 02; lo fija el test
`solo_se_mueve_la_unidad_activa_de_la_cola`, `game_systems.rs:1468`):

- **Mover** (casilla vacía): paga el coste de la ruta A* — 1 PA por cada llanura entrada, más
  según terreno (test `:1032`: un salto de dos llanuras paga 2 PA)—; si no llega, 🚫 y no se mueve.
- **Atacar** (enemigo en destino): 1 PA (`:234-238`), dentro del rango efectivo del entorno
  (`:223`); cuerpo a cuerpo (distancia 1) o a distancia, mismo gasto.
- **Gratis**: el `CASO C` (destino ocupado por aliada) no gasta PA y no se mueve; y un objetivo
  fuera de rango/visión (`:224-231`) corta con `continue` sin tocar nada.

Con 0 PA la activa sigue teniendo el rol pero el juego ya no la deja hacer nada — y los anillos
cian se apagan (GDD 09). El rol sólo cambia cuando algo emite el fin de turno.

**Ya cableada (plan 098)**: la habilidad especial con `H` (doc 031) lee este rol con un coste de
≥2 PA ([GDD 03:85](../../gdd/03-combate.md)) y es el **quinto consumidor** de la tabla de §2 — el
único uso que consume el presupuesto entero (2 PA), así que una unidad recién movida (≤1 PA) no
puede usarla. Sus cuatro puertas, sus dos ramas por rasgo y el estado de la WIP corregida están en
[habilidades-especiales.md](../sistema_combate/habilidades-especiales.md).

## 5. Ejemplo trabajado: el nivel 1, turno a turno

La cola del nivel 1 (reserva + oleada del doc 030) es `[Trasgo (16), Héroe (15), Orco (11),
Soldado (10)]` con `indice_actual = 0` (la fija el test de escena
`la_escena_crea_camara_y_cuatro_unidades`, `main.rs`).

1. **Trasgo (rol sobre él)**: es enemigo, la IA lo mueve y, al agotar su presupuesto útil, emite
   `EventoFinTurno`. Las otras tres ni se enteran: pos y PA intactos (test `:1409`).
2. **Héroe (rol sobre él)**: turno humano. Un clic en una casilla vacía de dos llanuras le cuesta
   2 PA y lo mueve; un clic en el Orco (distancia 1) cuesta 1 PA y emite `EventoAtaque` con
   `atacante` = Héroe. `Espacio` cierra su turno aunque le queden PA.
3. **Orco**: igual que el Trasgo, pero la IA lo mueve hacia la reserva; si no hay camino ni
   objetivos, fin de turno inmediato.
4. **Soldado**: último de la cola; su `EventoFinTurno` pasa el índice a `len` → reset a 0 +
   `EventoFinRondaGlobal`: la economía cobra mantenimiento y **todos** recargan 2 PA. El rol
   vuelve al Trasgo y la ronda 2 empieza.

Si en el paso 2 el Héroe muere por el contraataque del Orco, la purga quita su entrada: la lista
queda en tres y el índice se reajusta según su posición (tabla canónica en el GDD 02) — el rol
nunca se queda huérfano.

## Relacionado

- La cola como recurso con referencias (fantasmas, purga, out of bounds):
  [cola-de-iniciativa.md](cola-de-iniciativa.md).
- Contrato de diseño: [GDD 02 — Sistema de turnos](../../gdd/02-turnos.md) (rol y avance) y
  [GDD 03 — Combate](../../gdd/03-combate.md) (rangos, `H`, rasgos); controles y anillos en
  [GDD 09](../../gdd/09-ui-controles.md).
- Qué hace el cierre de ronda con el presupuesto recargado:
  [economia-de-ronda.md](economia-de-ronda.md).
- Cómo viaja `EventoAtaque` hasta el daño: [cadena-de-mensajes.md](../sistema_combate/cadena-de-mensajes.md).
- Teoría del tablero hexagonal (rango = distancia cúbica): [hex_grid](../hex_grid/readme.md).