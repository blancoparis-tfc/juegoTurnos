# TODO - Hex Tactics

Lista de tareas pendientes para completar el desarrollo del motor táctico hexagonal.

> El diseño completo del juego (reglas, números, controles) está destilado en el **GDD**: [`doc/gdd/`](doc/gdd/). Este archivo es el estado de trabajo; el GDD es el contrato de diseño.

## 📋 Estructura Básica

- [x] Crear estructura de proyecto Rust con Bevy
- [x] Configurar `Cargo.toml` con dependencias principales
- [x] Implementar sistema de coordenadas hexagonales (q, r, s)
- [x] Documentar invariante matemático q + r + s = 0 (ver `src/hex_grid.rs`)

## 🎮 Lógica de Juego

### Coordenadas Hexagonales
- [x] Implementar estructura `HexCoord`
- [x] Crear constructor seguro que calcula automáticamente `s`
- [x] Implementar método `distancia_a()` sin raíces cuadradas
- [ ] Implementar método `distancia_lineal()` para movimiento diagonal
- [x] Añadir método para acceso a vecinos → implementado como `obtener_vecino(direccion: u8)` (ver `src/hex_grid.rs`)

### Tablero Táctico
- [x] Definir enum `TipoTerreno` (Llanura, Bosque, Montana, Casa)
- [x] Crear estructura `TableroTactico` con HashMap
- [ ] Implementar método `obtener_terreno(&self, coord: &HexCoord) -> Option<&TipoTerreno>`
- [ ] Añadir soporte para unidades en el tablero (ocupación por casilla)
- [x] Implementar sistema de movimiento por turnos → `sistema_movimiento_tactico` (mueve unidad activa y gasta 1 PA, dirección fija por ahora)
- [ ] Hacer el movimiento por entrada del ratón (evento `EventoOrdenMovimiento`, ver `doc/Parte1-Esqueleto/007`)

### Operadores Matemáticos
- [x] Sobrecargar operador `+` para suma vectorial
- [ ] Sobrecargar operador `-` para resta vectorial
- [ ] Implementar multiplicación escalar (`HexCoord * i32`)
- [ ] Añadir método `rotar_90_grados()` para rotaciones

## 🎨 Renderizado con Bevy

### Configuración Básica
- [x] Configurar ventana principal (1280x720)
- [x] Establecer título "Proyecto Hex-tactis"
- [ ] Añadir sistema de cámaras ortográficas
- [ ] Configurar sistema de coordenadas para hexágonos

### Integración con Bevy (conectar lo ya escrito)
- [ ] Registrar recursos en `App`: `.init_resource::<ColaIniciativa>()` y `.init_resource::<TesoreriaJugador>()`
- [ ] Registrar sistemas en `App`: `.add_systems(Update, ...)` con `calcular_linea_de_tiempo`, `sistema_movimiento_tactico`, `sistema_economia_ronda`
- [ ] Crear/spawnar unidades de prueba (entidades con `Unidad`, `PosicionHex`, `Estadisticas`, `PuntosAccion`)
- [ ] Definir el orden de ejecución de los sistemas (iniciativa antes que movimiento)

### Componentes Gráficos
- [ ] Crear componente `HexTile` para renderizar casillas
- [ ] Implementar shaders personalizados para hexágonos
- [ ] Añadir soporte para diferentes texturas por tipo de terreno
- [ ] Crear sistema de selección visual (resaltado)

### Interfaz de Usuario
- [ ] Diseñar HUD básico (turnos, unidades seleccionadas)
- [ ] Implementar sistema de menús pausados
- [ ] Añadir botones para acciones comunes
- [ ] Crear sistema de tooltips para información contextual

## 🔍 Pathfinding y Lógica de Juego

### Algoritmos de Ruta
- [x] Añadir dependencia `pathfinding`
- [ ] Implementar búsqueda A* para movimiento hexagonal
- [ ] Crear sistema de obstáculos dinámicos
- [ ] Añadir soporte para costos variables por terreno

### Sistema de Turnos
- [x] Implementar estructura de jugador/tropo activa → `ColaIniciativa` (orden + índice actual, ver `src/game_systems.rs`)
- [x] Calcular línea de tiempo por velocidad → `calcular_linea_de_tiempo()`
- [ ] Crear sistema de acciones disponibles por unidad
- [x] Añadir lógica de puntos de acción (AP) → componente `PuntosAccion` (se gasta al moverse y se rellena al fin de ronda)
- [x] Fin de ronda: economía + reset de PA → `sistema_economia_ronda()`
- [ ] Avance de turno: pasar `indice_actual` a la siguiente unidad de la cola (`gestionar_avance_turno`)

## 💾 Persistencia y Configuración

### Guardado/Carga
- [x] Añadir dependencias `serde` y `ron`
- [ ] Implementar serialización para `HexCoord`
- [ ] Crear sistema de guardado de partidas
- [ ] Implementar carga de partidas guardadas

### Configuración
- [ ] Crear archivo `config.ron` con opciones por defecto
- [ ] Implementar sistema de configuración en tiempo real
- [ ] Añadir soporte para resoluciones personalizadas
- [ ] Configurar opciones de sonido/música

## 🧪 Testing y Calidad

### Tests Unitarios
- [x] Escribir tests para `HexCoord::new()` → `hex_grid::tests::constructor_calcula_s_y_preserva_q_r`
- [x] Testear método `distancia_a()` con casos conocidos → 5 tests en `hex_grid::tests`
- [x] Verificar invariante q + r + s = 0 → `invariante_se_mantiene_en_rejilla` (rejilla -5..=5)
- [x] Testear operadores matemáticos (+, -) → solo `+` tiene tests (la resta aún no está implementada)

### Tests de Integración
- [ ] Crear tests para pathfinding básico
- [x] Testear sistema de turnos simple → 5 tests en `game_systems::tests` (iniciativa, movimiento/PA, economía) con `App` + `MinimalPlugins` — 2026-11-29
- [ ] Verificar renderizado de tablero pequeño
- [ ] Testear carga/guardado de partidas

## 📦 Documentación

### Código
- [x] Completar documentación `///` (rustdoc) de los sistemas en `src/game_systems.rs` → los 3 sistemas, componentes y recursos tienen doc comment — 2026-11-29

### Usuarios
- [x] Crear archivo README.md básico
- [ ] Añadir sección de instalación detallada (el README ya tiene "Compilación y Ejecución" y un "Contribuir" breve; falta detalle de prerequisitos por SO)
- [x] Escribir guía de desarrollo para contribuyentes → `AGENTES.md` documenta estructura, comandos y convenciones del repo — 2026-11-29
- [ ] Crear documentación de API con rustdoc
- [ ] Añadir ejemplos de integración con Bevy

## 🚀 Features Avanzadas (Futuro)

### Mejoras Gráficas
- [ ] Implementar zoom y panorámica en el tablero
- [ ] Añadir efectos visuales para movimientos/ataques
- [ ] Crear sistema de animaciones para unidades
- [ ] Implementar iluminación dinámica

### Gameplay
- [ ] Sistema de línea de visión (line of sight)
- [ ] Implementar área de efecto (AoE) para habilidades
- [ ] Añadir soporte para unidades aliadas/enemigas
- [ ] Crear sistema de objetivos tácticos

### Optimizaciones
- [ ] Implementar pooling de objetos para mejor rendimiento
- [ ] Añadir sistema de carga diferida para grandes mapas
- [ ] Optimizar cálculos de pathfinding para mapas estáticos
- [ ] Implementar compresión para guardados grandes

## 📝 Notas Técnicas

### Pendientes de Decisión
- [x] Definir sistema de coordenadas → se eligieron **coordenadas cúbicas** (q, r, s) con invariante `q + r + s = 0`
- [ ] Decidir formato final para archivos de mapa (JSON vs RON)
- [x] Establecer convenciones de naming para direcciones hexagonales → 6 direcciones fijas en `VECINOS_DIRECCIONALES` (0-5)
- [ ] Definir estructura de paquetes para multiplayer

### Investigar
- [ ] Explorar alternativas a Bevy para renderizado 2D puro
- [ ] Evaluar librerías de UI más avanzadas
- [ ] Investigar sistemas de scripting para lógica de juego
- [ ] Analizar opciones para multiplayer en tiempo real

## 🎯 Próximos Pasos Sugeridos

1. **Prioridad Alta**: Conectar en `main.rs` (recursos + sistemas + spawn de unidades) para que la lógica deje de ser `dead_code`
2. **Prioridad Alta**: Movimiento por ratón (`EventoOrdenMovimiento`) en lugar de dirección fija
3. **Prioridad Media**: Avance de turno (`gestionar_avance_turno`) y tests de `HexCoord`
4. **Prioridad Media**: Componente `HexTile` y renderizado del tablero
5. **Prioridad Baja**: Operadores `-` y multiplicación escalar, rustdoc completo

---

Última actualización: 29 de noviembre de 2026 (revisión de estado contra el código; `cargo test`: 20/20 en verde)
