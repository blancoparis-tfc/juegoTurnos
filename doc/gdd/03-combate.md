# 03 — Combate

> Pasos de origen: 004 (reglas base), 010 (clic contextual), 012 (contraataques), 013 (distancia), 014 (modificadores de entorno), 031 (habilidades), 025/026 (feedback visual)

Los pasos 004–014 están implementados: `procesar_combate` / `gestionar_bajas` (`src/combat_system.rs`,
55 tests en la batería de combate), clic contextual (`src/game_systems.rs`), anillos (`src/render_system.rs`)
y modificadores de entorno (`src/environment_system.rs`). Los números flotantes del feedback visual
(025) ya están (`src/vfx_system.rs`); las barras de vida (026) también
(`src/render_system.rs`, §1 nacimiento + §2 reactiva); las habilidades (031) también
(`src/skill_system.rs`, plan 098).

## 🖱️ El clic decide (010, 013) ✅

Sobre una casilla objetivo, por orden:

| Destino | Regla |
|---|---|
| Fuera del tablero | rechazado, no gasta nada |
| **Aliado** adyacente | **bloqueo físico** — no gasta PA, no mueve (muro amigo) |
| **Casilla libre** | mover — ruta A* de un clic (coste según terreno, ver 07) |
| **Enemigo** dentro de `rango_ataque` (y del `rango_efectivo` del entorno) | **atacar: 1 PA** → `EventoAtaque` |

UX: anillos **cian** (movimiento) en vecinas libres, anillos **rojos** `srgba(0.95,0.2,0.2,0.70)` sobre enemigos atacables, ningún anillo sobre aliados. Movimiento por **ruta A* de un clic** (el coste lo manda el terreno, ver 07); ataque hasta `rango_ataque`.

![qué pinta cada clic según la casilla](assets/03-combate/anillos-clic.svg)

## ⚔️ Fórmula de daño (004 + 012 + 014) — determinista ✅

Implementada en `procesar_combate` (`src/combat_system.rs`): ventaja de rasgo +25 %, altura +15 %,
lluvia ×0.80 para `Distancia`, contraataque ×0.75, flanqueo que anula armadura **y** cobertura
(`obtener_bono_defensa_terreno`, que da Llanura 0 / Bosque +5 / Montaña +8 / Agua −3) y suelo de daño 1.

```
multiplicador = 1.0
              + 0.25  si el rasgo del atacante tiene ventaja sobre el del defensor (triángulo)
              + 0.15  si elevación(atacante) > elevación(defensor)
              × 0.80  si Lluvia y el atacante tiene Rasgo::Distancia   (−20 %)
              × 0.75  si es contraataque                               (−25 %)
dano_bruto = round(dano_base × multiplicador)
defensa_efectiva = 0                          si el objetivo está flanqueado
                 = max(0, defensa_base + bono_terreno)   en caso contrario
dano_final = max(1, dano_bruto − defensa_efectiva)       ← siempre pica ≥1
muerte si vida_actual ≤ 0
```

Bonos de terreno defensivo (014): Llanura **0**, Bosque **+5**, Montaña **+8**, Agua **−3** (vado expuesto). Flanqueo anula armadura **y** cobertura.

![triángulo de rasgos con la arista ampliada](assets/03-combate/triangulo-rasgos.svg)

## 🔺 Triángulo de rasgos (004, 018) ✅

`RasgoCombate { InfanteriaLigera, Distancia, Caballeria, Anticaballeria }` (el código deletrea Caballería como `Cabelleria`), guardados como `Vec` → **unidades híbridas** (Jinete Arquero). Ventaja = **+25 % de daño**:

- **Infantería Ligera** vence a **Distancia**
- **Distancia** vence a **Caballería**
- **Caballería** vence a **Infantería Ligera**
- **Anticaballería** vence a **Caballería** (arista ampliada del 018, plan 068)

Multi-rasgo: basta que cualquier par ( atacante×defensor ) cumpla la ventaja.

> ✅ Arista implementada (plan 068): 018 añade `Anticaballeria` (la aprende la Infantería Ligera al nivel 2) y la decisión de este GDD — la arista **Anticaballería→Caballería** entra en el triángulo ampliado — está codificada en `tiene_ventaja_rasgo` (`src/combat_system.rs:259`) con su propio test (`la_arista_anticaballeria_contra_caballeria_da_ventaja`). Teoría detallada (por qué el ciclo, álgebra de híbridos y estado de la arista): [concepto de triángulo de rasgos](../conceptos/sistema_combate/triangulo-de-rasgos.md).

**Flanqueo colectivo / Ataque Combinado** (004): si al objetivo le rodea un aliado con **algún rasgo distinto** del atacante principal → `defensa_efectiva = 0`. Solo en ataques directos, nunca en contraataques. Se señaliza en pantalla con «¡FLANQUEO!» (025). Teoría detallada (geometría del anillo, conjuntos de rasgos y casos frontera): [concepto de flanqueo colectivo](../conceptos/sistema_combate/flanqueo-colectivo.md).

![ejemplo con números: altura +25 % y flanqueo](assets/03-combate/ejemplo-flanqueo-altura.svg)

**Altura** (004): `Elevacion { Llanura = 0, Colina = 1, Montana = 2 }`; atacar desde cota más alta = **+15 %**. Teoría detallada (por qué premia solo al atacante, la comparación estricta y su diferencia con la cobertura del terreno): [concepto de altura](../conceptos/sistema_combate/altura.md).

## 🏹 Contraataque (012) ✅

Si el defensor **sobrevive**, el golpe fue **cuerpo a cuerpo (distancia 1)** y **no era ya un contraataque**:

- Devuelve el golpe a **×0.75** de potencia, **sin gastar sus PA**, sin aplicar flanqueo, resuelto en el fotograma siguiente (`commands.queue` en `procesar_combate`, `src/combat_system.rs:259-264`). Cadena de longitud exactamente 1 — nunca hay contra-contraataque. Vive **dentro de `procesar_combate`**, no como sistema propio.
- Los ataques a distancia >1 **no** sufren contraataque (inmunidad del arquero; variante con penalización en vez de inmunidad quedó descartada 💡).

![cuerpo a cuerpo contra ataque a distancia 2](assets/03-combate/contraataque.svg)

## 🏹 Combate a distancia (013) ✅

- `PerfilCombate.rango_ataque`: **1 = cuerpo a cuerpo**, **2+ = distancia** (arqueros); se persiste en el guardado de campaña (`save_system.rs`).
- Coste del disparo: 1 PA. Alcance real limitado por el entorno (Noche/Niebla → 1, ver 06): la puerta CASO A de `sistema_movimiento_tactico` usa `calcular_rango_efectivo` (`src/game_systems.rs:218`).
- Geometría de radio hexagonal exacta: `obtener_casillas_en_rango(N)` (`src/hex_grid.rs:185`) con bucle cúbico (`dr ∈ [max(−N, −dq−N), min(N, −dq+N)]`), sin raíces; el disco rojo lo pinta `actualizar_indicadores_rango` (`src/render_system.rs:294`).

## 🌟 Habilidades especiales (031) ✅

Tecla **`H`**, solo humano, exige **≥2 PA** (se anula si la unidad ya se movió). Dependiendo del rasgo de la unidad activa:

| Rasgo | Habilidad | Efecto |
|---|---|---|
| Infantería | **Vendaje de Campo** | **+25 PV** a sí misma y aliados adyacentes (distancia ≤1), tope vida máxima |
| Distancia | **Flecha Perforante** | enemigo vivo más cercano dentro del rango efectivo (empate: menos vida): **`dano_base + 12` puro** — ignora defensa, terreno y armadura |

> ✅ Implementadas (plan 098): `procesar_habilidad_especial` (`src/skill_system.rs:34`) en el Update núcleo con `.after(procesar_combate)` y `.before` del pipeline de muerte (`gestionar_bajas`, `limpiar_cola_iniciativa`, `procesar_subida_nivel`) bajo `run_if(EnCombate)`. Cuatro puertas, la única con aviso la de PA: H en el fotograma exacto, cola no vacía, activa existente y del jugador, ≥2 PA — con todas las unidades a 2 PA máximos, mover deja ≤1 PA y la habilidad se anula como manda esta sección. La Flecha elige al enemigo vivo por tupla `(distancia, vida)` (cercanía primero, empate menos vida) y, si muere, emite `EventoUnidadEliminada` a mano —la habilidad escribe la vida en directo, fuera de `EventoAtaque`— y suma **+50 XP** de golpe de gracia a la activa; el Vendaje cura a la activa y a los aliados a ≤1 con tope en vida máxima. 14 tests en [la batería de `skill_system`](../tests/bateria-tests-skill-system.md).

## 📈 Experiencia de combate

- XP: **+50** por golpe de gracia, **+10** por impacto sin muerte ✅ (en `procesar_combate`; el golpe de gracia de la Flecha Perforante suma **+50** directo a la activa, plan 098; ver 04 para niveles, también ✅).
- **Números flotantes** (025) ✅: cada golpe muestra `−X` rojo subiendo a 45 px/s durante **1.1 s** en Z=20; «¡FLANQUEO!» añadido al mensaje; nivel up en dorado. Canal desacoplado `EventoTextoFlotante` (`src/vfx_system.rs`, cableado en `main.rs` y con emisor en `procesar_combate`/`procesar_subida_nivel`/`procesar_habilidad_especial`).
- **Barras de vida** (026) ✅: hijas de cada ficha (anchura `1.1·R`, alto 6, Y `−0.58·R`), vaciado de derecha a izquierda, semáforo: verde >50 %, amarillo 25–50 %, rojo <25 %. Reactivas a `Changed<Estadisticas>`. Implementadas en `src/render_system.rs` (planes 087/088: `agregar_barras_vida_unidades` + `actualizar_barras_vida`).

## Roster de ejemplo del esqueleto (001/009/010/013) ✅

| Unidad | PV | Vel | Daño | Def | Rango | Rasgo |
|---|---:|---:|---:|---:|---:|---|
| Comandante (Héroe) | 100 | 15 | 25 | 10 | 1 | InfanteriaLigera |
| Soldado Arquero | 60 | 10 | 15 | 5 | 2 | Distancia |
| Guerrero Orco (enemigo) | 50 | 12 | 18 | 5 | 1 | Distancia† |

† el orco de prueba del doc 010 usaba `Distancia`; la oleada objetivo (030) lo redefine como
`InfanteriaLigera` — manda 030. Desde el plan 094 el orco de prueba **ya no vive en la escena**:
`configurar_escena` deja el enemigo a la oleada del doc 030.

En la app real (plan 094): los enemigos los spawnea la oleada de `desplegar_desde_reserva`
(orco en `(2,−3)` con los números de 05 —85 PV/18 daño/6 def, vel 11, `InfanteriaLigera`—);
héroe y arquero llegan de la reserva base de `desplegar_desde_reserva` (el «Soldado Arquero» se
llama «Arquero Recluta» en `save_system.rs`) y se despliegan en `(0,1)`/`(0,2)`.
