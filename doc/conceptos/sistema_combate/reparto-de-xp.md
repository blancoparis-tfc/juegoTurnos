# El reparto de XP: participación y golpe de gracia

La experiencia es el tercer premio del pipeline de [`combat_system.rs`](../../../src/combat_system.rs): cada golpe resuelto paga XP **solo al atacante** — +10 si el objetivo sobrevive, +50 si el atacante lo remata. Es la economía que empuja al jugador a jugar al juego que el diseño quiere que juegue.

> **Los números canónicos y la progresión viven en el [GDD 04 — Progresión](../../gdd/04-progresion.md)** (+50/+10, umbral de nivel `100 × (nivel + 1)`, umbrales acumulados 100/300/600 diagramados en [curva-niveles.svg](../../gdd/assets/04-progresion/curva-niveles.svg)). Este documento es la teoría del *reparto*: por qué esos dos números, por qué el defensor no cobra, y qué parte de la máquina aún no está montada.

## Los dos pagos y su intención

| Evento | Paga | Qué incentiva |
|---|---|---|
| Impacto sin muerte | **+10 XP** al atacante | **Participar**: un ataque flojo contra un tanque nunca es tiempo perdido — sin este pago, golpear al duro es "castigado" por el sistema y las partidas se estancan evitando combates. |
| Golpe de gracia (vida ≤ 0) | **+50 XP** al atacante (en vez de los 10) | **Concentrar fuego**: rematar vale 5× más que golpear. Dos impactos + un remate rinden más que cinco impactos repartidos, así que el sistema empuja a rematar objetivos en vez de magullar varios. |

El multiplicador del remate no es un bonus *además*: el remate **sustituye** el +10 por +50 (en el código es `if murio { += 50 } else { += 10 }`). Un último golpe nunca paga 60.

## Un solo verdugo: la marca `murio`

```rust
let mut murio = false;
if let Ok((mut stats_def, _)) = query_estado.get_mut(evento.defensor) {
    stats_def.vida_actual -= dano_final;
    if stats_def.vida_actual <= 0 { murio = true; }   // se marca ANTES de tocar la XP
}
```

El flag se escribe **en el mismo golpe** que baja la vida a ≤ 0, justo antes de repartir la XP. Consecuencia de diseño: el *last-hit* tiene un único dueño — el que disparó el golpe que cruzó el umbral — y `EventoUnidadEliminada { victima, asesino }` lleva exatamente al mismo. No hay "asistencia" ni XP compartida (a propósito: reparto simple y legible, sin contadores paralelos; los futuros contadores de bajas — 025 y compañía — leen ese mismo mensaje, no inventan el suyo).

Y el pago es **solo al atacante**: el defensor no gana XP por recibir golpes. Defender es gratis para el agresor; si el defensor cobrara por aguantar, tanquear sería la jugada óptima del diseño. Los tests `ventaja_de_rasgo_suma_25_por_ciento` (aserto explícito `xp(def) == 0`) y `golpe_de_gracia_da_50_xp_y_emite_mensaje` fijan ambas cosas.

![Quién cobra en cada desenlace, sobre el tablero](assets/reparto-de-xp/reparto-en-combate.svg)

*Dos desenlaces, una regla: impacto normal → +10 y el Orco sigue en pie; remate → la marca `murio` decide el +50 y dispara el mensaje de muerte. En ambos casos el defensor cobra 0.*

## Lo que el código hace hoy — y la máquina que falta

Hoy el módulo **paga y acumula**: escribe `xp_actual` en el componente `Experiencia`. Todo lo que convierte XP en poder **no existe todavía**:

```text
✅ golpe resuelto → +10 / +50 → xp_actual +=  ... (funciona, tests lo fijan)
📝 xp_actual ≥ umbral → nivel += 1, excedente se conserva  → paso 017
📝 nivel → desbloqueo de rasgos (p. ej. Anticaballería, nivel 2) → paso 018
📝 veteranía (más PV/daño por nivel en despliegue)             → GDD 04 / 016
```

El umbral canónico es `100 × (nivel + 1)` **por nivel** — 100 para llegar a 1, otros 200 para el 2 (acumulado 300), otros 300 para el 3 (acumulado 600)— con bucle `while` para subir varios niveles de un golpe y excedente conservado. Un solo +10 nunca sube nada, pero un +50 sobre un soldado recién estrenado sí puede cruzar el umbral: cuando 017 monte la comprobación, el orden "pagar → comprobar umbral" debe ir **en el mismo sitio** donde hoy se paga, para no duplicar la comprobación por sistema.

![La tubería de XP: lo que corre hoy y la rama pendiente](assets/reparto-de-xp/xp-hoy-vs-017.svg)

*La parte verde funciona y está cubierta por tests; la ámbar es diseño decidido (GDD 04) sin código: nadie lee hoy `nivel`. Un soldado con 5.000 XP es hoy, a todos los efectos, un recluta.*

## Tabla estado (código ↔ GDD 04)

| Regla | Estado | Fijado por |
|---|---|---|
| +10 impacto / +50 remate, solo al atacante | ✅ implementado | tests `ventaja_de_rasgo…` y `golpe_de_gracia…` |
| Un solo verdugo (`murio` antes de la XP) | ✅ implementado | test del remate + mensaje con `asesino` |
| Acumulación en `xp_actual` | ✅ implementado | tests del bloque 3 |
| Subida de `nivel` con umbral `100×(nivel+1)`, excedente y `while` | 📝 017 — `nivel` nunca avanza y nadie lo lee | — |
| Rasgos desbloqueados por nivel (`Anticaballería`) | 📝 018 (y exige la variante nueva en el enum: ver [triangulo-de-rasgos.md](triangulo-de-rasgos.md)) | — |
| Contraataques que generen XP | 📝 012 — hoy no existen contraataques; cuando lleguen pagarán lo mismo (es el mismo pipeline) | — |

## Referencias

- **[GDD 04 — Progresión](../../gdd/04-progresion.md)**: umbrales, veteranía y la [curva de niveles](../../gdd/assets/04-progresion/curva-niveles.svg) (diagrama canónico, no se redibuja aquí).
- **[readme del módulo](readme.md)**: el pago dentro del pipeline de `procesar_combate`.
- **[cadena-de-mensajes.md](cadena-de-mensajes.md)**: el mensaje de muerte que acompaña al +50.
- **[triangulo-de-rasgos.md](triangulo-de-rasgos.md)**: qué desbloquea el nivel 2 (018).
- **[Batería de tests](../../tests/bateria-tests/bateria-tests-combat-system.md)**: los asertos de XP en los bloques 3 y 4.
- Pasos de origen: [004](../../Parte1-Esqueleto/004-sistema-combate-eventos-bevy.md) (XP base), [017](../../Parte1-Esqueleto/017-sistema-subida-nivel-level-up.md) y [018](../../Parte1-Esqueleto/018-desbloqueo-rasgos-por-nivel.md).
