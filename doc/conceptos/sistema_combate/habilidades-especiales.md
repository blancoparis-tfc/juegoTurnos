# Habilidades especiales: un gasto de 2 PA que no pasa por `EventoAtaque`

> Concepto. Explica qué es la habilidad especial del doc 031 —tecla **`H`**, solo humano, **≥2 PA**—
> sus dos ramas por rasgo (Vendaje de Campo y Flecha Perforante), por qué escribe el mundo en
> directo en vez de ordenar un ataque, y cuál es el estado honesto de la implementación (GDD ✅ desde
> el plan 098, con las desviaciones del 031 corregidas). Las cifras canónicas viven en el
> [GDD 03](../../gdd/03-combate.md) (§Habilidades especiales) y el procedimiento en el
> [paso 031](../../Parte2-motor-ia/031-HABILIDADES-ESPECIALES-ACTIVAS-EN.md).

## 1. Qué es `H`

La habilidad es una **activación directa** del rol activo (ver
[unidad-activa.md](../turnos/unidad-activa.md)): pulsar `H` en el fotograma exacto, con la unidad
del índice siendo del jugador, gasta **2 PA** y ejecuta el poder del rasgo de esa unidad:

| Rasgo | Habilidad | Efecto (GDD 03) |
|---|---|---|
| Infantería | **Vendaje de Campo** | **+25 PV** a sí misma y a los aliados adyacentes (distancia ≤1), con tope en `vida_maxima` |
| Distancia | **Flecha Perforante** | enemigo vivo más cercano dentro del rango efectivo (empate: menos vida): **`dano_base + 12` puro** — ignora defensa, terreno y armadura |

El rasgo decide la rama: `perfil.rasgos.contains(&RasgoCombate::Distancia)` bifurca entre las dos;
todo lo demás es Infantería. La tabla del triángulo de rasgos y su teoría están en
[triangulo-de-rasgos.md](triangulo-de-rasgos.md).

La diferencia de arquitectura con un golpe normal es deliberada: el ratón y la IA ordenan ataques
con `EventoAtaque` y `procesar_combate` los resuelve (ver [cadena-de-mensajes.md](cadena-de-mensajes.md));
la habilidad **no** es una orden sino una activación: escribe PA y vida en directo y notifica con
`EventoTextoFlotante` (el canal de los números flotantes, 025). Consecuencia: sin fórmula de daño,
sin multiplicadores apilables, sin contraataque — y también sin el pipeline de muerte automático:
la habilidad lo dispara a mano con `EventoUnidadEliminada` (ver §5).

## 2. Las cuatro puertas

![las cuatro puertas de H y la bifurcación por rasgo](assets/habilidades-especiales/las-puertas-de-la-habilidad.svg)

El flujo del 031 es una cadena de guardas baratas antes de gastar nada:

1. **`H` just_pressed** — solo el fotograma de pulsación, no el estado de la tecla.
2. **Cola no vacía** — sin `ColaIniciativa` no hay rol activo.
3. **La activa existe y es humana** — lectura con `get()` + `else { return }` (el mismo patrón
   fantasma-seguro del panel de ficha); si el bando no es el jugador, nada.
4. **≥ 2 PA** — la única puerta que avisa: texto flotante naranja «¡Sin PA suficientes!» sobre la
   activa. Las demás cortan en silencio.

La puerta 4 es a la vez el freno táctico: si acabas de mover dos casillas te quedas con 0 PA y la
habilidad se anula — mover o gastar el poder, decide tú (GDD 09 lista `H` como control del turno).

## 3. Rama A — Flecha Perforante

![la rama A: búsqueda de objetivo, daño puro y sin contraataque](assets/habilidades-especiales/flecha-perforante.svg)

- **Objetivo**: el enemigo **vivo** (`vida_actual > 0`, `!bando_jugador`) más cercano dentro de
  `calcular_rango_efectivo(rango_base)` — el mismo alcance que usa la puerta CASO A del movimiento,
  así que Noche/Niebla lo recorta a 1; empate de cercanía, gana el de **menos vida** (rematar, no
  abrir hueco).
- **Daño**: `dano_base + 12` **puro**: sin `round` de fórmula, sin multiplicador de rasgo/altura,
  sin defensa del objetivo, sin bono de terreno y **sin contraataque** (no viaja por `EventoAtaque`,
  luego nadie devuelve golpes). Es el único daño del juego que ignora el
  [stacking de modificadores](stacking-de-modificadores.md) entero.
- **Feedback**: VFX cian «−X ¡PERFORANTE!» sobre el objetivo; sin objetivo a tiro, aviso naranja y
  no se gasta nada.

Con el roster actual: el **Arquero Recluta** (daño 15, Distancia) lanza **27 de daño puro**. Contra
el Orco de la oleada (defensa 6), un golpe normal le haría `15 − 6 = 9`; la flecha, 27. Contra el
Caudillo blindado (defensa 10), normal `5`, flecha `27`. El ejemplo del propio 031 sube la apuesta
—caudillo atrincherado en Montana con 20 de defensa recibe 32 puros— pero la defensa de terreno aún
es diseño 📝 (014): el código de hoy no la suma, así que hoy el comparable es el de arriba.

## 4. Rama B — Vendaje de Campo

![la rama B: anillo de radio 1, tope de vida y VFX verde](assets/habilidades-especiales/vendaje-de-campo.svg)

- **Ámbito**: la propia activa y todo aliado a **distancia ≤1** (el anillo de vecinos del
  [hex_grid](../hex_grid/readme.md)); fomenta formaciones compactas en primera línea.
- **Curación**: `+25 PV` a cada una, recortado con `.min(vida_maxima)` —sanar de más no llena la
  barra por encima del tope— y solo cuenta como curada quien **recupera** algo (vida al máximo no
  dispara VFX).
- **Feedback**: un VFX verde «+X PV» por unidad curada, simultáneos; el log resume cuántas.

Ejemplo: Héroe a `55/100` y Soldado adyacente a `40/60` → tras `H`: `80/100` y `60/60` (tope), dos
textos verdes a la vez y las dos barras volviendo a verde (las barras son reactivas a
`Changed<Estadisticas>`, 026).

## 5. Estado honesto (2026-12-21, plan 098)

- **Implementado y cableado**: `procesar_habilidad_especial` (`src/skill_system.rs:34`) vive en el
  Update núcleo con `.after(procesar_combate)` y `.before` del pipeline de muerte
  (`gestionar_bajas`, `limpiar_cola_iniciativa`, `procesar_subida_nivel`) bajo
  `run_if(EnCombate)`; GDD 03 en ✅, fila en el [mapa de arquitectura](../../arquitectura/readme.md)
  y 14 tests en la [batería de `skill_system`](../../tests/bateria-tests-skill-system.md).
- **Agendado a propósito**: `.after(procesar_combate)` evita el doble golpe (un enemigo ya muerto
  por un golpe normal no vuelve a recibir flecha — la búsqueda solo mira `vida_actual > 0`); los
  tres `.before` del pipeline de muerte hacen que la muerte que la Flecha provoque se resuelva en el
  **mismo fotograma** (despawn, purga de cola y fin de batalla), sin doble despawn.
- **Las cuatro desviaciones de la WIP, corregidas** (ver §5 anterior en el historial de git):
  1. **bug de PA en la rama A**: el coste se cobra ahora con `pa.actuales -= COSTE_PA_HABILIDAD`
     sobre la copia mutuable de la query (`q_unidades.get_mut`), en ambas ramas;
  2. **rama B vacía**: el Vendaje de Campo está implementado (+25 con tope a la activa y a los
     aliados a ≤1, VFX verde solo por quien recupera);
  3. **sistema no registrado**: `main.rs` lo añade al Update núcleo con `run_if(EnCombate)`;
  4. **muerte saltada**: la Flecha emite `EventoUnidadEliminada` a mano cuando el objetivo cae a
     0 PV — la escritura directa no pasa por `procesar_combate`, el único emisor normal — y suma
     **+50 XP** de golpe de gracia a la activa.
- **Desviación consciente respecto al 031**: la nota del propio 031 («`gestionar_bajas` revisa en
  cada fotograma si alguna unidad tiene vida ≤ 0») está desfasada respecto al código — la muerte es
  por mensaje desde `procesar_combate` y `gestionar_bajas` la consume; por eso la Flecha emite el
  mensaje a mano en vez de esperar un barrido que no existe.
- **Lo que la WIP aportó y se quedó**: `tracing::info!` en vez de los `println!` del 031 (la
  convención del repo) y el módulo `skill_system` (sin la `s` de `skills_system` del 031).

## Relacionado

- El rol que consume y su presupuesto de PA: [unidad-activa.md](../turnos/unidad-activa.md).
- Por qué un golpe normal viaja por `EventoAtaque` y la habilidad no:
  [cadena-de-mensajes.md](cadena-de-mensajes.md).
- El rasgo que bifurca las ramas: [triangulo-de-rasgos.md](triangulo-de-rasgos.md); el daño puro
  como excepción al apilado: [stacking-de-modificadores.md](stacking-de-modificadores.md).
- Contrato de diseño: [GDD 03 — Combate](../../gdd/03-combate.md) y controles en
  [GDD 09](../../gdd/09-ui-controles.md); procedimiento: [paso 031](../../Parte2-motor-ia/031-HABILIDADES-ESPECIALES-ACTIVAS-EN.md).
- El canal de feedback: números flotantes (`EventoTextoFlotante`), Batería de
  [vfx_system](../../tests/bateria-tests-vfx-system.md).