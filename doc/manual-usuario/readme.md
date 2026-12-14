# 🎮 Manual de usuario — Hex Tactics

> **Hex Tactics** es un prototipo en desarrollo activo. Este manual describe **lo que ya
> funciona hoy** (verificado contra el código el 2026-12-14, 295 tests en verde); lo que
> falta por implementar vive al final, en [Próximamente](#10-próximamente). Las reglas de
> diseño completas (incluidas las aún no implementadas) están en el
> [GDD](../gdd/readme.md).

## 1. Qué es Hex Tactics

Hex Tactics es un **juego táctico por turnos en cuadrícula hexagonal**: comandas una
escuadra de héroes y veteranos que sobreviven entre batallas — suben de nivel,
desbloquean rasgos, se curan a medias y arrastran sus heridas de un mapa a otro — en un
«wargame de bolsillo» de reglas legibles: un triángulo de rasgos, bonos de altura y
flanqueo, y un clima que cambia cada pocas rondas.

Hoy el juego es una **batalla sandbox**: un mapa procedural de 61 hexágonos, tu escuadra
desplegada, un enemigo que actúa solo por su cuenta y guardado de campaña. Aún no hay
pantalla de victoria ni objetivo de mapa: la batalla «termina» cuando cae el último
enemigo, pero el juego no lo anuncia (eso llega con el doc 027).

## 2. Arrancar el juego

Necesitas [Rust](https://rustup.rs) (edición estable) instalado. Desde la raíz del repo:

```bash
cargo run --features bevy/dynamic_linking
```

Se abre la ventana **«Proyecto Hex-tactics»** (1280×720). La primera ejecución compila
Bevy y tarda varios minutos; las siguientes son rápidas.

La batalla inicial te pone frente a:

| Unidad | Bando | PV | Daño | Velocidad | Rasgo | Posición |
|---|:---:|---:|---:|---:|---|---|
| Comandante (Héroe) | 🟦 aliado | 100 | 25 | 15 | `Infantería Ligera` | `(0, 1)` |
| Arquero Recluta | 🟦 aliado | 60 | 15 | 10 | `Distancia` | `(0, 2)` |
| Enemigo | 🟥 enemigo | 50 | 18 | 12 | `Distancia` | `(1, 0)` |

El tablero es procedural (radio 4 → 61 hexágonos, biomas llanura/bosque/montaña/agua);
tu enemigo del ejemplo suele pisar **Bosque** (+5 de defensa), y hay 5 zonas despejadas
donde se despliega tu escuadra.

## 3. Controles

![Controles del juego: teclado WASD/flechas, tecla C, Espacio, F5/F9 y ratón](assets/readme/controles.svg)

*Los controles reales del prototipo actual. `H` (habilidad), `1/2/3` (tienda) y `M`
(música) aún no existen: ver [Próximamente](#10-próximamente).*

| Entrada | Acción |
|---|---|
| **W A S D** / **flechas** | Paneo de la cámara (550 px/s × zoom; en diagonal no va más rápido) |
| **Rueda del ratón** | Zoom ortográfico, acotado **0.45 – 2.50** (menor escala = más cerca) |
| **C** | Recentra la cámara al origen (0, 0) — solo la posición; el zoom se conserva |
| **Clic izquierdo** | Contextual: casilla libre en el anillo **cian** → mover; enemigo en el anillo **rojo** → atacar; aliado → nada (bloqueo) |
| **Espacio** | Terminar el turno de la unidad activa |
| **F5** / **F9** | Guardar / cargar la campaña en `campana_guardad.ron` |

## 4. Tu primera batalla

![Bucle de juego del GDD](../gdd/assets/readme/bucle-juego.svg)

*Bucle de juego completo (diagrama del GDD): despliegue → ronda → turno → cierre global
→ progreso → victoria.*

**La iniciativa manda**: las unidades actúan en orden de **velocidad** (tu héroe, 15,
abre la batalla; luego el enemigo, 12; al final tu arquero, 10). En tu turno tienes
**2 PA** (puntos de acción) que se recargan completos cada ronda:

- **Mover** cuesta PA según el terreno (ver la tabla de abajo); la ruta óptima la
  calcula un A* y puedes verla previsualizada antes de confirmar.
- **Atacar** cuesta 1 PA y solo funciona contra enemigos dentro de tu **alcance** (el
  anillo rojo).

Al terminar tu turno (`Espacio`), si quedan unidades del bando enemigo, estos actúan
solos (ver [El enemigo](#10-el-enemigo-ia)). Cuando **todas** las unidades han pasado,
se cierra la **ronda global**:

1. **Economía**: ingresas +30 de oro (simulado: 3 casas × 10) y pagas el mantenimiento de
   tus tropas no-heroe; la tesorería nunca baja de 0.
2. **Recarga de PA** para la siguiente ronda.
3. **Entorno**: cada 3 rondas alterna **día/noche**, y el clima puede ser **Despejado**,
   **Lluvia** o **Niebla**.

### El terreno importa

| Terreno | Coste de mover | Defensa que otorga |
|---|---:|---:|
| Llanura | 1 PA | +0 |
| Casa | 1 PA | +0 |
| Bosque | 2 PA (3 en lluvia) | +5 |
| Montaña | 2 PA | +8 |
| Agua | ⛔ infranqueable | −3 |

El entorno también cambia las reglas: **de noche o con niebla** la visibilidad cae y tus
arqueros solo disparan a **1 casilla**; **con lluvia** el bosque se embarra (3 PA) y los
ataques a distancia pierden un **20 %** de daño.

## 5. El combate

Haces clic sobre un enemigo dentro del anillo rojo y se resuelve al instante, con estos
modificadores acumulativos:

| Modificador | Efecto |
|---|---|
| **Triángulo de rasgos** | +25 % de daño si tu rasgo vence al del enemigo: `Infantería Ligera` > `Distancia` > `Caballería` > `Infantería Ligera`, y `Anticaballería` > `Caballería` |
| **Altura** | +15 % si atacas desde un nivel superior (llanura 0 / colina 1 / montaña 2) |
| **Lluvia** | ×0.80 si el atacante es `Distancia` |
| **Contraataque** | El defensor superviviente a **1 casilla** responde con ×0.75 de potencia (a distancia no hay contraataque) |
| **Flanqueo colectivo** | Si aliados con un rasgo distinto al tuyo rodean al objetivo, su defensa (y su cobertura) queda **anulada** |

La fórmula final es determinista: **daño = `round(daño base × multiplicadores) − defensa
efectiva`, con un suelo de 1** (nadie puede «curarse» restando negativo). La defensa
efectiva es la base del defensor + el bono de su terreno.

Cada golpe da **+10 XP** al atacante, y el golpe de gracia (last-hit) suma **+50 XP**
extra: incentiva a rematar.

![Ejemplo de combate sobre el tablero](assets/readme/ejemplo-combate.svg)

*El ejemplo real de la escena inicial: tu héroe `[Infantería Ligera]` (25 de daño) ataca
al enemigo `[Distancia]` (5 de defensa base) que pisa Bosque (+5). La ventaja de rasgo
sube el golpe a `round(25 × 1.25) = 31`; la defensa efectiva es `5 + 5 = 10`; el daño
final es **21 por golpe**: el enemigo cae 50 → 29 → 8 → 0 en tres turnos y tu héroe suma
10 + 10 + 50 = **70 XP**.*

## 6. La HUD

![Boceto de la HUD: barra superior y ficha de unidad activa](assets/readme/hud.svg)

*La HUD actual: barra superior de contexto y ficha de la unidad con el turno.*

- **Barra superior**: `Oro | Ronda | Momento (día/noche) | Clima` y un recordatorio de
  teclas (`[Espacio] Fin Turno  [F5] Guardar`).
- **Ficha de unidad**: muestra la unidad **cuyo turno es ahora** — bando (ALIADO/ENEMIGO),
  nivel con su progreso de XP (`nivel (xp/umbral)`), vida (PV), PA restantes, ataque,
  defensa, alcance y rasgos.

Aún no hay números flotantes de daño ni barras de vida sobre las fichas (docs 025/026).

## 7. Progresión y veteranos

- **Niveles**: el umbral es `100 × (nivel + 1)`; el XP excedente se conserva y una unidad
  puede subir varios niveles de golpe.
- **Mejoras permanentes** al subir: los **héroes** ganan +15 PV máx / +4 daño / +2
  defensa; las **tropas regulares** +10 / +3 / +1. Al subir también curas «adrenalina»
  (+10 PV, sin exceder la vida máxima).
- **Rasgos**: en el **nivel 2** todas las tropas desbloquean su segunda especialización
  (`Infantería Ligera` → `Anticaballería`, `Distancia` → `Caballería`, `Caballería` →
  `Infantería Ligera`); en el **nivel 4** solo los héroes ganan su rasgo maestro.
- **Veteranos**: tus unidades sobreviven entre batallas con su XP, nivel, rasgos y
  heridas (`F5` las guarda); al desplegar una campaña nueva arrastran fatiga según sus
  heridas.

## 8. Guardar y cargar

- **F5** guarda la campaña en `campana_guardad.ron` (junto al ejecutable, en la raíz del
  repo): unidades supervivientes del jugador con sus estadísticas y la tesorería.
- **F9** la carga de vuelta. Si el archivo no existe o está corrupto, el juego lo registra
  en la consola y sigue sin cerrarse.

## 9. El enemigo (IA)

El bando enemigo **actúa solo**, con un pulso de 0.6 s entre acciones para que puedas
seguir cómo «piensa». Sus prioridades, en orden:

1. **Atacar** al objetivo de menos vida que tenga a tiro.
2. **Avanzar** con A* hacia el enemigo más cercano (ignora el terreno infranqueable).
3. **Terminar el turno** si no puede hacer nada más.

Las acciones del enemigo y el balance de la ronda se trazan en la consola (⚔️ 💰 🔄), por
si quieres seguir la partida sin olhar la ventana.

## 10. Próximamente

Mecánicas diseñadas en el GDD (📝) que **aún no están en el juego**:

| Mecánica | Doc |
|---|---|
| Pantallas de victoria/derrota (+100 oro) | 027 |
| Reinicio de mapa con curación +30 | 028 |
| Tienda de campaña (teclas 1/2/3) | 029 |
| Oleadas enemigas escaladas | 030 |
| Habilidad especial con **H** (2 PA) | 031 |
| HUD inferior dinámico con controles contextuales | 032 |
| Números flotantes de daño | 025 |
| Barras de vida sobre las fichas | 026 |
| Efectos de sonido y música (mute con **M**) | 033/034 |
| Minimapa y niebla de guerra | 043–048 |
| Ingresos reales de las casas del tablero (hoy son +30 simulados) | 029 |

## 11. Para profundizar

- [GDD](../gdd/readme.md) — contrato de diseño: reglas y números exactos del juego.
- [TDD](../tdd/readme.md) — fotografía técnica de lo implementado (módulos, turnos,
  combate, render).
- [Conceptos](../conceptos/) — teoría: tablero hexagonal, coordenadas cúbicas,
  control de cámara…
- [Baterías de tests](../tests/) — qué verifica cada test del código.
- [Mapa de arquitectura ECS](../arquitectura/readme.md) — inventario de componentes,
  recursos y sistemas.
- [TODO.md](../../TODO.md) — estado vivo del desarrollo.