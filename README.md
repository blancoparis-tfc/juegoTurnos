# Hex Tactics

Juego táctico por turnos en cuadrícula hexagonal, en Rust + Bevy 0.20.1.

**[🎮 Manual de usuario](doc/manual-usuario/readme.md)** — cómo arrancar, controles,
combate, HUD, progresión y guardado.

## 📊 Estado de implementación (2026-12-14)

**295 tests en verde.** Los 19 pasos del esqueleto (`doc/Parte1-Esqueleto/`) están
implementados (anillos de rango, turnos y rondas, combate con triángulo de rasgos,
contraataques, terreno y clima, persistencia RON, veteranos, subida de nivel, rasgos por
nivel y HUD), y de la Parte 2 ya hay cableados el A* con previsualización de ruta
(073/074), el generador procedural de mapas (075–078), la IA enemiga por prioridades
(079), el escenario inicial conmutable (080) y el control de cámara WASD/rueda/`C`
(082–083).

Faltan victoria/derrota, tienda, habilidad `H`, números flotantes y barras de vida: la
sección «Próximamente» del manual las lista con su doc de origen.

La tabla paso a paso está en [`doc/Parte1-Esqueleto/readme.md`](doc/Parte1-Esqueleto/readme.md)
y [`doc/Parte2-motor-ia/readme.md`](doc/Parte2-motor-ia/readme.md); el estado vivo del
trabajo en [`TODO.md`](TODO.md), el contrato de diseño en [`doc/gdd/`](doc/gdd/) y la
fotografía técnica en [`doc/tdd/`](doc/tdd/).