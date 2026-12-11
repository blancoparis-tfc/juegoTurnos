# Plan 063 — El anillo rojo lee el alcance efectivo (mitad visual del doc 014 §3)

> Fecha: 2026-12-11 · Estado: ✅ ejecutado · Puerta de entrada: OK explícito del humano
> («pues hacer lo que falta?»), tras la auditoría código↔GDD de la misma sesión.

## Contexto

La auditoría código↔GDD dejó una divergencia funcional viva: el GDD 06 (línea 11) y el
doc 014 §3 (línea 211) mandan que la validación de clic y los anillos rojos usen el mismo
cálculo —«lógica y UX nunca discrepan»—, pero `actualizar_indicadores_rango` pinta el disco
rojo con el `rango_ataque` **crudo** (`render_system.rs:283`). De noche un arquero rango 2
muestra anillos rojos a distancia 2 donde el clic ya no dispara (`sistema_movimiento_tactico`
sí recorta, bloque 9 de `game_systems`).

El plan 062 dejó la deuda fotografiada a propósito: el test
`de_noche_el_anillo_rojo_sigue_el_rango_crudo` está diseñado para **fallar en cuanto alguien
cable el recorte** y prescribe invertirlo a «el anillo se recorta» (precedente:
`la_casa_no_otorga_bono_plano_de_defensa` de la batería de entorno). Este plan paga esa
deuda: es la mitad **visual** exacta del bullet de render del doc 014 §3 que faltaba (la
firma `Res<EntornoBatalla>` y la guarda `!entorno.is_changed()` ya estaban desde el 062).

## Decisiones

1. **Cablear la llamada que faltaba**: en el bucle rojo de `actualizar_indicadores_rango`,
   `obtener_casillas_en_rango(entorno.calcular_rango_efectivo(perfil_activo.rango_ataque))`.
   No se toca la firma ni la guarda (ya del 062).
2. **Invertir el test trampa, no crear uno nuevo**: `de_noche_el_anillo_rojo_sigue_el_rango_crudo`
   → `de_noche_el_anillo_rojo_se_recorta_al_rango_efectivo`. Mismo escenario (arquero rango 2
   en (0,1), enemiga en (2,0), Noche fijada **antes** del update, un solo `app.update()`),
   aserciones al revés: 6 cian y **0 rojos** + la casilla de la enemiga sin anillo. El
   contraste de día ya lo fija `enemigo_a_distancia_dos_recibe_anillo_rojo` (bloque 4.c),
   así que no hace falta test nuevo: el conteo del crate sigue en **170** y el de la batería
   de render en **33**.
3. **Figura con el nombre del test invertido** (regla 1:1): nace
   `render-de_noche_el_anillo_rojo_se_recorta_al_rango_efectivo.svg` y se **bora** la vieja
   `render-de_noche_el_anillo_rojo_sigue_el_rango_crudo.svg` (si no queda, `verificar-1a1.py`
   la marca huérfana). Se corrige además el texto de la línea 28 de
   `render-el_cambio_de_entorno_reconstruye_los_anillos.svg` («el disco aun pinta el rango
   crudo» deja de ser cierto; la activa de ese test es de rango 1 y el recorte la deja igual).
4. **Docs**: sección 4.d + fila + galería + «NO cubre» + «Relación» de la batería de
   `render_system`; fila del bloque 2 y líneas 78/88 de la de `environment_system`; bala
   «El alcance rige el ataque, no el movimiento» de la de `game_systems`. Los planes
   061/062 **no se tocan** (historial firmado: describen el estado de su día).
5. **Fuera de alcance** (las otras dos divergencias de la auditoría, cada una con su plan si
   el humano lo pide): `RADIO_HEXAGONO` 50→40 (divergencia declarada en la propia batería de
   render, nota de números final) y la arista `Anticaballeria` del triángulo (GDD 03 L51).

## Fase 0 — Base

- [x] — 2026-12-11 `cargo test` → **170/170** antes de tocar nada (HEAD limpio en `579c8b4`;
      los únicos warnings los 4 dead_code de siempre).

## Fase A — Cablear el recorte (`src/render_system.rs`)

- [x] — 2026-12-11 Bucle rojo: `let rango_efectivo = entorno.calcular_rango_efectivo(perfil_activo.rango_ataque)`
      y `obtener_casillas_en_rango(rango_efectivo)`; comentario reescrito (doc 014 §3:
      lógica y UX nunca discrepan; de día el recorte es inocuo).
- [x] — 2026-12-11 Comentarios que mentirían después del cable, los 4 reescritos: cabecera
      del bloque 4, doc de `app_indicadores()`, cabecera del bloque 4.d (planes 062/063,
      recuerda la inversión del trampa) y comentario interno de
      `el_cambio_de_entorno_reconstruye_los_anillos`.

## Fase B — Invertir el test trampa

- [x] — 2026-12-11 `de_noche_el_anillo_rojo_se_recorta_al_rango_efectivo`: mismo escenario que el
      trampa; `rojo.is_empty()` + la casilla de la enemiga sin anillo (estilo de
      `enemigo_fuera_de_rango_no_recibe_anillo`). Doc comment recordando la inversión.
- [x] — 2026-12-11 `cargo test render_system` → **33/33** · `cargo test` → **170/170**
      (tras el cableado el trampa invierte solo; no hubo que ajustar ninguna otra aserción:
      el default Día·Despejado del resto de la batería deja el recorte en «inocuo»).

## Fase C — Figuras (regla 1:1)

- [x] — 2026-12-11 Nace `render-de_noche_el_anillo_rojo_se_recorta_al_rango_efectivo.svg`: noche,
      arquero, enemiga a distancia 2 **sin anillo**, anillo verde punteado (alcance
      efectivo 1) sobre el gris (rango base 2), caja ASERCIONES `cian == 6 (vecindad) · rojo == 0`.
      Estilo de las 6 del plan 061: fondo `#0f172a` `rx="12"`, `viewBox` + `width="100%"`,
      paleta, **sin tildes**.
- [x] — 2026-12-11 Se bora `render-de_noche_el_anillo_rojo_sigue_el_rango_crudo.svg`.
- [x] — 2026-12-11 Texto de la línea 28 de `render-el_cambio_de_entorno_reconstruye_los_anillos.svg`
      corregido a «la geometria no cambia: activa de rango 1, el recorte no la afecta».

## Fase D — Docs

- [x] — 2026-12-11 `doc/tests/bateria-tests-render-system.md`: intro de 4.d (el disco **sí** lee el
      alcance efectivo), fila invertida (nombre + qué comprueba + por qué importa + figura),
      galería, bala «NO cubre» reescrita (queda solo el matiz de Niebla fotografiada),
      bala «Relación» doc 014 §3, y la fila de reconstrucción («cableado futuro» → cableado).
- [x] — 2026-12-11 `doc/tests/bateria-tests-environment-system.md`: fila de
      `la_noche_recorta_al_arquero_a_un_hexagono` (los anillos ya se recortan), línea 78
      (la mitad visual ya no es pendiente) y bala «Relación» 4.d.
- [x] — 2026-12-11 `doc/tests/bateria-tests-game-systems.md`: bala «El alcance rige el ataque…»
      (línea ~364): los anillos pintan el alcance efectivo desde el 063.
- [x] — 2026-12-11 `doc/tests/verificar-1a1.py`: **sin cambios** (mismo número de tests y de filas;
      solo cambian el nombre del test y el de su figura).

## Fase E — Verificación

- [x] — 2026-12-11 `cargo test` completo → **170/170**.
- [x] — 2026-12-11 `python doc/tests/verificar-1a1.py` → **exit 0** (render 33 filas = 33 tests;
      crate entero 37+39+35+33+9+17; figuras 175 = 170 citadas + 5 exentas, sin huérfanas).
- [x] — 2026-12-11 `python doc/tests/medir-svg.py` → las **2 figuras tocadas OK** (la nueva y
      la de reconstrucción, ambas parsean). El barrido completo sigue dando los **5 defectos
      preexistentes** (DESBORDE/SOLAPE en 5 figuras de `juego-`/`main-`/`render-indicadores-`
      que este plan no toca; `git status` las confirma sin modificar desde HEAD).
- [x] — 2026-12-11 Revisión visual Edge headless: la figura nueva (arquero + recorte verde,
      enemiga sin anillo, caja de aserciones legible) y la de reconstrucción (texto corregido
      sin desborde) — ambas correctas, sin tildes visibles.
- [x] — 2026-12-11 Firmar las casillas de este plan con fecha real + «Notas de ejecución».
- [x] — 2026-12-11 Mirror `C:\Users\blanc\.opencode\plan\051-…` sincronizado (copia idéntica).
- [ ] — Commit con OK explícito del humano (pendiente al momento de firmar).

## Notas de ejecución

1. **El cableado fue una línea + comentarios**: `entorno` ya estaba en la firma del sistema
   desde el 062 y la guarda `!entorno.is_changed()` ya disparaba la reconstrucción; solo
   faltaba la llamada `calcular_rango_efectivo` en el bucle rojo. Sin tocar firma, guarda ni
   helper `anillos_por_color`.
2. **La inversión del trampa no costó ninguna otra aserción**: las 32 filas restantes de la
   batería corren en Día·Despejado (recorte inocuo) o sin entorno mutado; el propio test de
   reconstrucción usa una activa de rango 1 cuyo disco no cambia con el recorte, así que sus
   aserciones de identidad (6 nuevas / 0 viejas) siguen en pie tal cual.
3. **Defectos preexistentes del medidor**: los 5 DESBORDE/SOLAPE del barrido completo de
   `medir-svg.py` son de figuras anteriores a este plan (planes 059/060 y anteriores) y
   quedan como deuda fotográfica aparte; no se tocan aquí por criterio de alcance (mismo
   criterio que el plan 062, que midió solo sus figuras).
4. **GDD 06 L11 «lógica y UX nunca discrepan»**: con este plan la frase deja de ser
   aspiracional para el alcance efectivo — validación de clic (`sistema_movimiento_tactico`,
   bloque 9) y disco rojo (`actualizar_indicadores_rango`, bloque 4.d) leen la misma
   función. Las otras dos divergencias de la auditoría (RADIO_HEXAGONO 50→40 y arista
   `Anticaballeria`) siguen vivas y a la espera de decisión del humano.
5. **Niebla**: el recorte cubre Noche y Niebla por igual (`calcular_rango_efectivo` ya las
   combinaba desde el 059), pero en la batería de render solo está fotografiada la Noche;
   la Niebla a nivel de anillos queda apuntada en la bala «NO cubre» de la batería. Lluvia/
   Niebla aún no los activa nadie en partida real (generador de clima pendiente).