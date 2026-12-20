# 05 — Economía y estrategia de campaña

> Pasos de origen: 003 (economía de ronda), 015/016 (campaña persistente), 029 (tienda), 030 (oleadas enemigas), 045 (+50 Oro por exploración), 027 (+100 Oro victoria)

## 💰 Economía durante la batalla (003) ✅

Implementado y con tests en `src/game_systems.rs` (`sistema_economia_ronda`, `:284`), registrado en
`Update` de `main.rs` desde el plan 040: solo corre al recibir `EventoFinRondaGlobal`, y el reset de
PA y el suelo de banquisa (dinero < 0 → 0) van en el mismo sistema.

Al terminar cada ronda global (`sistema_economia_ronda`):

```
balance = ingresos_casas − Σ mantenimiento (no héroes)
tesoreria.dinero += balance
PA de todas las unidades → máximo
```

| Regla | Valor |
|---|---|
| Mantenimiento por unidad | `EconomiaUnidad.costo_mantenimiento` (por unidad) |
| Héroes | **no pagan mantenimiento** (`es_heroe = true`) |
| Ingresos de casas | 3 casas × 10 Oro = **30** (simulado; el diseño objetivo los lee del tablero 💡) |

## 🏦 Flujo de oro entre batallas

| Concepto | Valor | Paso |
|---|---|---|
| Victoria en batalla | **+100 Oro** | 027 |
| Explorar el 100 % del mapa (bono único por mapa) | **+50 Oro** | 045 |
| Guardado de campaña (F5/F9) ✅ · guardado automático de la victoria (027) ✅ (`verificar_fin_batalla` emite `EventoGuardarCampana`, plan 089) | al ganar y con F5/F9 (`.ron`) | 015/027 |

![ingresos y gastos de la campaña](assets/05-economia/flujo-oro.svg)

## 🛒 Tienda de campaña (029) 📝

Menú integrado en el banner de Victoria, teclas `1/2/3` mientras dura el estado. El escuadrón está topado a **5 unidades** (`aliados en tablero + reserva`); la curación no se bloquea. Lo comprado va a `ejercito_reserva` y se despliega al pulsar `ENTER` (los supervivientes del mapa se anteponen a los reclutas).

| Tecla | Producto | Precio | Estadísticas al reclutar |
|:---:|---|---:|---|
| `1` | **Soldado de Línea** | **60 Oro** | 90 PV, 22 daño, 8 def, rango 1, iniciativa 12, `Rasgo::Infanteria` |
| `2` | **Arquero Explorador** | **80 Oro** | 70 PV, 20 daño, 4 def, rango 2, iniciativa 15, `Rasgo::Distancia` |
| `3` | **Raciones Médicas** | **40 Oro** | cura **+40 PV** a todos los supervivientes (tablero y reserva), tope vida máxima |

Sinergia de diseño: reclutar `Distancia` habilita el **Ataque Combinado** (flanqueo con dos rasgos distintos, ver 03).

## 👹 Escalado de dificultad enemiga (030) 📝

Los enemigos crecen en cantidad y calidad con `campana.nivel_mapa_actual`, para compensar que los veteranos del jugador ganan **+25 PV** y **+5 Daño** por nivel. Escalado: `escalado = nivel − 1` → **`+15 PV`**, **`+3 Daño`** y **`+1 Defensa`** por nivel sobre sus bases.

| Enemigo | Base (PV / daño / def / rango / init / rasgo) | Aparece | Spawn |
|---|---|:--:|---|
| Guerrero Orco | 85 / 18 / 6 / 1 / 11 / Infantería | siempre | (2,−3) |
| Explorador Trasgo | 65 / 16 / 4 / 1 / 16 / Infantería | siempre | (1,−3) |
| Arquero Esqueleto | 60 / 17 / 3 / **2** / 14 / Distancia | nivel ≥ 2 | (3,−3) |
| Caudillo Blindado | 110 / 22 / 10 / 1 / 9 / Infantería | nivel ≥ 3 | (0,−2) |

Progresión objetivo:

| Nivel | Despliegue | Bonus | Reto táctico |
|:--:|---|---|---|
| 1 | Orco + Trasgo | +0 | cuerpo a cuerpo, aprender a flanquear |
| 2 | + Arquero Esqueleto | +15 PV / +3 Daño | cobertura a 2 hexágonos; bosque (+5 def) o Noche (rango→1) clave |
| 3+ | + Caudillo Blindado (140 PV, 12 def a nivel 3) | +30 PV / +6 Daño | exige **Ataque Combinado** |

Máximo **4 enemigos** por mapa; el escalado numérico crece sin tope. Todos los enemigos con **2 PA**. Las 9 coordenadas de despliegue seguras (5 aliadas + 4 enemigas) se fuerzan a Llanura en la generación del mapa (ver 01).

![spawns enemigos por nivel y su escalado](assets/05-economia/oleadas-nivel.svg)

## Decisión abierta

- Formato final de datos de mapa/campaña: **RON** en uso para campaña (015); JSON vs RON sin cerrar para mapas → ver 12.
