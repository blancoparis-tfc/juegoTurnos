# 🏛️ ARQUITECTURA MAESTRA DEL PROYECTO: HEX-TACTICS (RUST & BEVY 0.15+)

Este documento consolida la arquitectura completa de **Hex-Tactics**, un videojuego de estrategia táctica por turnos sobre tableros hexagonales construido con el patrón **ECS (Entity Component System)** en **Rust** y **Bevy 0.15+**. Sirve como guía de referencia para verificar la organización de módulos, las dependencias de `Cargo.toml` y el flujo de ejecución completo del bucle de juego.

---

## 📁 1. Árbol de Directorios y Módulos (`src/`)

La arquitectura separa estrictamente los **datos matemáticos** (`HexCoord`), los **recursos globales** (`TableroTactico`, `EntornoBatalla`), la **lógica reactiva** (eventos y estados) y la **representación audiovisual** (`Text2d`, `AudioPlayer`, `Bevy UI`):

```text
hex_tactics/
├── Cargo.toml                  # Dependencias (bevy, serde, ron, rand) y optimización
├── campana_guardada.ron        # Archivo de guardado generado dinámicamente (F5 / Victoria)
├── assets/
│   └── audio/                  # Efectos de sonido (.ogg) y pista ambiental en bucle
│       ├── musica_batalla.ogg
│       ├── paso.ogg
│       ├── espada.ogg
│       ├── flecha.ogg
│       ├── curacion.ogg
│       └── victoria.ogg
└── src/
    ├── main.rs                 # Punto de entrada: registra Estados, Eventos, Recursos y Sistemas
    ├── hex_grid.rs             # Geometría hexagonal axial (q, r), distancias y conversión a píxeles
    ├── game_systems.rs         # Entidades base (Unidad), ColaIniciativa, turnos y oleadas enemigas
    ├── pathfinding_system.rs   # Algoritmo A* hexagonal con costes por terreno y clima
    ├── combat_system.rs        # Daño, contraataque, flanqueo (Ataque Combinado), XP y niveles
    ├── environment_system.rs   # Ciclo Día/Noche, clima dinámico y modificadores de rango/movimiento
    ├── ai_system.rs            # Inteligencia Artificial enemiga con temporizador visual y A*
    ├── skills_system.rs        # Habilidades activas por rasgo (Flecha Perforante / Vendaje de Campo)
    ├── render_system.rs        # Generación procedural de mapas, mallas 2D, indicadores y barras de vida
    ├── camera_system.rs        # Control de cámara 2D (WASD/Flechas) y zoom ortográfico con ratón
    ├── vfx_system.rs           # Textos flotantes animados en el mundo 2D (daño, flanqueo, nivel)
    ├── ui_system.rs            # HUD superior (ronda, clima, oro) e inferior (stats y controles)
    ├── audio_system.rs         # Banco de efectos de sonido, música en bucle y Fade In/Out
    ├── battle_end_system.rs    # Máquina de estados (EnCombate, Victoria, Derrota) y reinicio de mapa
    ├── shop_system.rs          # Tienda y reclutamiento entre batallas (teclas 1, 2 y 3)
    └── save_system.rs          # Serialización de campaña, oro y veteranos en formato RON (F5/F9)
```

---

## 📦 2. Configuración Consolidada de `Cargo.toml`

El archivo `Cargo.toml` incluye las dependencias necesarias para el motor gráfico, la generación procedural de mapas y el guardado de campaña, además de una optimización de compilación para que el modo desarrollo (`cargo run`) funcione a **60 FPS fluidos**:

```toml
[package]
name = "hex_tactics"
version = "0.1.0"
edition = "2021"

[dependencies]
bevy = "0.15"
serde = { version = "1.0", features = ["derive"] }
ron = "0.8"
rand = "0.8"

# Optimiza las dependencias (especialmente Bevy) incluso en modo debug
[profile.dev.package."*"]
opt-level = 3

# Optimización suave para tu propio código sin ralentizar la compilación incremental
[profile.dev]
opt-level = 1
```

---

## 🔄 3. Flujo de Ejecución y Ciclo de Vida (ECS)

El motor coordina todos los módulos mediante tres fases principales en `src/main.rs`:

1. **Fase `Startup` (Inicialización):**
   * Precarga los clips `.ogg` en `BancoSonidos` y arranca `musica_batalla.ogg` con `Fade In`.
   * Construye el HUD superior e inferior y configura la cámara 2D.
   * Genera el primer mapa procedural (`radio = 4`, 61 hexágonos), despliega a las tropas de `DatosCampana` junto a la oleada enemiga y ordena la `ColaIniciativa`.
2. **Fase `Update` (Bucle de Batalla — `EstadoPartida::EnCombate`):**
   * **Entrada y Cámara:** El jugador explora con `WASD`/rueda del ratón, previsualiza rutas **A\*** con el cursor y mueve o ataca con clic izquierdo, o activa habilidades con **`H`**.
   * **IA Enemiga:** Cuando `bando_jugador == false`, `procesar_turno_ia` espera `0.6s` por acción, dispara si hay objetivo a tiro o avanza rodeando obstáculos con **A\***.
   * **Reacción Audiovisual:** Cada impacto dispara `EventoTextoFlotante` (números flotantes), `EventoSonido` (espadas/flechas) y actualiza el tamaño/color de `BarraVidaRelleno`.
3. **Transición de Campaña (`EstadoPartida::Victoria` -> `OnExit`):**
   * Al caer el último enemigo, `verificar_fin_batalla` otorga **`+100 Oro`**, guarda en `campana_guardada.ron`, atenúa la música (`Fade Out`) y muestra la **Tienda de Campaña** (`1`, `2`, `3`).
   * Al pulsar **`Enter`**, `.chain()` limpia las entidades viejas, cura `+30 PV` a los supervivientes, incrementa la semilla del mapa y despliega el siguiente nivel con enemigos escalados.

---

## 🎮 4. Ejemplos Prácticos de Interacción entre Módulos

* **Ejemplo 1 — Sinergia entre Entorno, A\* e IA (`environment_system` + `pathfinding_system` + `ai_system`):**
  * Llega la **Ronda 4** y el entorno cambia a **Noche + Lluvia**. El `rango_efectivo` de los arqueros cae a `1` y cruzar `Bosque` sube a `3 PA`. Un Arquero Esqueleto de la IA recalcula automáticamente su estrategia: al no poder disparar desde lejos, consulta `calcular_ruta_hexagonal`, evita los bosques costosos y rodea por `Llanura` para buscar el cuerpo a cuerpo.
* **Ejemplo 2 — Cadena Reactiva de Combate (`combat_system` + `vfx_system` + `audio_system` + `battle_end_system`):**
  * Tu Comandante y tu Arquero rodean al último Caudillo Blindado en lados opuestos. Al atacar, `combat_system` detecta el **Ataque Combinado** (anula la defensa), emite `EventoTextoFlotante` (`-30 ¡FLANQUEO!`), dispara `EventoSonido(TipoSonido::Espada)` y deja al jefe a `0 PV`. En ese mismo fotograma, `gestionar_bajas` despawnea al jefe, `procesar_subida_nivel` asciende a tu Comandante en dorado y `verificar_fin_batalla` abre la pantalla de Victoria con `+100 Oro`.
* **Ejemplo 3 — Persistencia y Escalado entre Mapas (`shop_system` + `save_system` + `render_system`):**
  * En la pantalla de Victoria del Nivel 1 tienes `165 Oro`. Pulsas **`2`** (`-80 Oro`) para reclutar un Arquero Explorador y **`F5`** para asegurar tu guardado en `campana_guardada.ron`. Al pulsar **`Enter`**, `render_system` genera una isla nueva con semilla `3126` y `generar_oleada_enemiga` despliega **3 enemigos** con `+15 PV` y `+3 Daño` extra para equilibrar tu nuevo escuadrón.
