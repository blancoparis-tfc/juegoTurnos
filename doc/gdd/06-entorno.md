# 06 — Entorno de batalla: día/noche y clima

> Pasos de origen: 014 (sistema ambiental), 022 (mapa), 023 (la IA lo padece y lo aprovecha), 043 (la niebla escala con él)

✅ Implementado en `src/environment_system.rs` (17 tests, batería `doc/tests/bateria-tests-environment-system.md`): el entorno es un **recurso global** `EntornoBatalla { ronda_actual, momento, clima }` con estado inicial `ronda 1 · Día · Despejado`, que avanza solo con el cierre de ronda global (`EventoFinRondaGlobal` → `actualizar_entorno_ronda`, ver 02).

## 🌗 Ciclo día/noche

- La `ronda_actual` crece 1 por ronda global; el momento alterna **cada 3 rondas** (`(ronda − 1) % 3 == 0` tras incrementar): cae la **Noche en la Ronda 4**, amanece en la **Ronda 7**, y así.
- Efectos de la Noche:
  - **Alcance**: `calcular_rango_efectivo(rango_base)` — cuerpo a cuerpo (≤1) siempre 1; los arqueros pasan a **rango efectivo 1** (también con Niebla). La validación de clic y los anillos rojos usan el mismo cálculo (lógica y UX nunca discrepan).
  - **Visión**: los radios de visión de la niebla de guerra se encogen (3→2; exploradores 4→3, ver 01/043).
- El render de indicadores se refresca también cuando `entorno.is_changed()`.

![rondas 1–9: noche en la 4, alba en la 7](assets/06-entorno/ciclo-dia-noche.svg)

## 🌧️ Clima `ClimaActual { Despejado, Lluvia, Niebla }` ✅ (efectos) · 📝 (disparador)

| Clima | Efecto |
|---|---|
| **Lluvia** | daño de las unidades con `Rasgo::Distancia` **×0.80** (−20 %, cuerdas mojadas) **y** el Bosque pasa a costar **3 PA** de entrada (embarrado, ver 07) |
| **Niebla** | rango efectivo de arqueros → **1** (igual que la Noche) |
| Despejado | sin modificadores |

⚠️ Estado del diseño: los efectos de clima están implementados *como consulta*, pero **ningún sistema activa Lluvia/Niebla todavía** — solo cambia el día/noche. Queda 📝 decidir el disparador (aleatorio por semilla de mapa o patrón por rondas). Propuesta abierta → ver 12.

## ⛰️ Terreno como combate (014) ✅

La defensa del defensor depende de dónde pisa: Llanura **0**, Bosque **+5** (cobertura), Montaña **+8** (roca fortificada), Agua **−3** (vado expuesto). El flanqueo anula este bono junto con la armadura (ver 03). La elevación (Colina/Montaña) da además +15 % a quien ataca desde arriba. Los bonos viven en `obtener_bono_defensa_terreno` (`src/environment_system.rs`) y los consume `procesar_combate`; el coste de entrada por terreno (Bosque 2 PA, 3 con lluvia) llega con el A* (020).
