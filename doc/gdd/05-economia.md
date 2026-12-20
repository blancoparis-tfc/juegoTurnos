# 05 — Economía y estrategia de campaña

> Pasos de origen: 003 (economía de ronda), 015/016 (campaña persistente), 029 (tienda), 030 (oleadas enemigas), 045 (+50 Oro por exploración), 027 (+100 Oro victoria)

## 💰 Economía durante la batalla (003) ✅

Implementado y con tests en `src/game_systems.rs` (`sistema_economia_ronda`, `:307`), registrado en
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

## 🛒 Tienda de campaña (029) ✅

Menú integrado en el banner de Victoria, teclas `1/2/3` mientras dura el estado. El escuadrón está topado a **5 unidades** (`aliados en tablero + reserva`); la curación no se bloquea. Lo comprado va a `ejercito_reserva` y se despliega al pulsar `ENTER` (los supervivientes del mapa se anteponen a los reclutas).

| Tecla | Producto | Precio | Estadísticas al reclutar |
|:---:|---|---:|---|
| `1` | **Soldado de Línea** | **60 Oro** | 90 PV, 22 daño, 8 def, rango 1, iniciativa 12, `Rasgo::Infanteria` |
| `2` | **Arquero Explorador** | **80 Oro** | 70 PV, 20 daño, 4 def, rango 2, iniciativa 15, `Rasgo::Distancia` |
| `3` | **Raciones Médicas** | **40 Oro** | cura **+40 PV** a todos los supervivientes (tablero y reserva), tope vida máxima |

Sinergia de diseño: reclutar `Distancia` habilita el **Ataque Combinado** (flanqueo con dos rasgos distintos, ver 03).

**Implementación (plan 093)**: `procesar_tienda_victoria` (`src/shop_system.rs:37`) registrada en
`Update` de `main.rs` con `run_if(in_state(Victoria))` —la octava puerta de estado—; el cartel de
victoria muestra el menú (§2.1). Adaptación a la API viva del repo: `iniciativa` → `velocidad`,
`Rasgo::Infanteria`/`Rasgo::Distancia` → `RasgoCombate::InfanteriaLigera`/`RasgoCombate::Distancia` y
`ejercito_reserva` → `campana.reserva_veteranos` con el flag `#[serde(default)] recluta: bool` en
`VeteranoGuardado` (los `.ron` viejos siguen cargando). Cada compra/curación emite un
`EventoGuardarCampana`; el guardado automático y el reset **fusionan** supervivientes ++ reclutas en
vez de sobrescribirlos (§2.2: supervivientes delante, reclutas detrás) y
`desplegar_reserva_en_tablero` **consume** la reserva al desplegar. **F9 se bloquea en `Victoria`**
(cargar a media tienda pisaría la reserva recién reforzada); F5 sigue vivo en todas partes. Tests:
[batería shop-system](../tests/bateria-tests-shop-system.md) (12).

**Desviaciones acotadas del doc 029** (plan 093):

- §3 pedía dos coordenadas extra en `zonas_despliegue_seguras` de `dibujar_tablero_inicial`
  (`(-3,3)`/`(1,2)`), pero en el plan 093 esa lista del generador no era donde desplegan las tropas;
  el arreglo real fue ampliar a **5** las zonas de despliegue de `desplegar_reserva_en_tablero`
  —`(0,1)`, `(0,2)`, `(-1,2)`, `(1,1)`, `(-2,2)`— que es el tope real del escuadrón. **Cerrado en el
  plan 094**: la lista del generador pasa a las **9 coordenadas del GDD 01** (5 aliadas + 4 enemigas,
  incluidas las dos de §3), todas forzadas a Llanura (ver 01).
- §1 contaba `aliados + reserva.len()`, pero con la semántica de fusión la reserva en `Victoria`
  contiene además el snapshot de supervivientes del guardado; el conteo del tope pasa a
  `aliados_actuales + reserva.filter(recluta).count()` para no contar doble.

## 👹 Escalado de dificultad enemiga (030) ✅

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

**Implementación (plan 094)**: el helper `generar_oleada_enemiga` (`src/game_systems.rs:444`, toma
`&mut Commands` —no es un sistema Bevy—) spawnea la oleada según `campana.nivel_mapa_actual` con las
posiciones y bases de la tabla, escalado `nivel − 1` (+15 PV / +3 daño / +1 def), tope de 4 enemigos
y todos con PA 2/2, `Experiencia::default()`, `Elevacion::Llanura`, `EconomiaUnidad` 0/no-héroe y la
malla de círculo rojo **compartida** con material propio en `Transform` Z = 10. Dos entradas la
activan: `desplegar_desde_reserva` (`:602`, cadena de `Startup` —mudado desde `save_system.rs`—),
que spawnea la oleada **antes** de desplegar la reserva, y `generar_oleada_mapa_nuevo` (`:629`,
4.º eslabón de la cadena `OnExit(Victoria)`), que spawnea la oleada del mapa nuevo para que la
campaña no se estaque desde el mapa 2. Desviaciones acotadas: la velocidad del orco se fijó en **11**
(la WIP tenía 9; el GDD manda) y las 9 zonas seguras del generador ya están alineadas (plan 094).
Tests: [batería game-systems](../tests/bateria-tests-game-systems.md) (bloque 11, 5 tests) y el
end-to-end de `main` (`el_orco_de_la_oleada_muere_en_cinco_golpes`).

![spawns enemigos por nivel y su escalado](assets/05-economia/oleadas-nivel.svg)

## Decisión abierta

- Formato final de datos de mapa/campaña: **RON** en uso para campaña (015); JSON vs RON sin cerrar para mapas → ver 12.
