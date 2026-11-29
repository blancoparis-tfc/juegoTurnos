**📑 DOCUMENTO DE DISEÑO DE JUEGO (GDD): PROYECTO HEX-TACTICS**

**1\. 🎯 Concepto de Juego y Core Loop**

Hex-Tactics es un juego de estrategia táctica por turnos sobre una cuadrícula hexagonal en 2D. Combina el combate táctico de escaramuzas a mediana escala (Skirmish) con el control territorial, la gestión económica y el desarrollo de una campaña persistente donde las unidades ganan veteranía. El estilo visual estará compuesto íntegramente por assets estáticos generados por Inteligencia Artificial.

El Core Loop (Bucle Principal):  
• Evaluar Línea de Tiempo: Determina cuál es la unidad activa en la cola global de iniciativa.  
• Mover Unidad / Capturar Casas: Desplazamiento por los hexágonos y conquista de infraestructura económica.  
• Combatir o Usar Habilidades: Gasto de puntos de acción en ataques, habilidades especiales o soporte táctico.  
• Fase de Ingresos y Suministros: Al final de la ronda global, se procesa la economía (Ingresos \- Mantenimiento) antes de reiniciar el ciclo.

**2\. 🗺️ El Tablero Hexagonal, Movimiento y Altura**

• Orientación: Hexágonos con punta hacia arriba (Pointy-topped) para facilitar el flujo lateral en pantallas panorámicas.  
• Sistema de Coordenadas: Axiales / Cúbicas (q, r, s). Es el estándar técnico que permite calcular distancias, rangos de ataque y algoritmos de caminos (A\*) mediante sumas y restas simples, eliminando excepciones lógicas.  
• Reglas de Movimiento: Cada casilla tiene 6 vecinos directos. No existen las diagonales.  
• Zonas de Control (ZoC): Si una unidad entra en una casilla adyacente a un enemigo de cuerpo a cuerpo, su movimiento se detiene de inmediato, obligándola a combatir o defenderse.  
• Variables de Altura (Terreno Altitudinal): Los hexágonos pueden tener diferentes niveles de elevación (Llanura vs. Colina/Montaña):  
  \- Bono de Altura: Atacar desde un hexágono elevado (Colina) hacia uno inferior otorga un \+15% de daño (ventaja de parábola o gravedad).  
  \- Bloqueo de Línea de Visión (LoS): Los hexágonos de Montaña o Bosque bloquean la trayectoria de proyectiles, a menos que la unidad atacante a distancia esté posicionada sobre una Colina elevada.

**3\. ⏳ Sistema de Turnos y Exploración**

El juego funciona mediante Activación Individual por Iniciativa:  
• La Línea de Tiempo: Al inicio del combate (y tras cada acción), todas las unidades del mapa se ordenan en una cola global según su estadística de Velocidad.  
• Activación: El juego procesa la cola unidad por unidad. Al llegar el turno de una tropa, el tablero se congela para las demás y esta gasta sus Puntos de Acción (PA) (cada unidad recibe 2 PA al activarse).  
• Niebla de Guerra (Fog of War) y Exploración: El mapa no es visible en su totalidad desde el inicio de la partida:  
  \- Rango de Visión: Cada unidad posee una variable Vision: U. Los hexágonos fuera de este rango permanecen ocultos en la oscuridad.  
  \- Emboscadas en Bosques: Las unidades enemigas en casillas de Bosque son completamente invisibles para el jugador hasta que una unidad aliada entre en un hexágono directamente vecino, haciendo crucial el uso previo de exploradores veloces (Scouts).

**4\. 💰 Capa Económica: Casas y Suministros**

El juego entrelaza la supervivencia táctica con la captura de infraestructura en el mapa.

• Ingresos (Casas): Las casas son los nodos económicos esenciales. Al finalizar una Ronda Completa (cuando todas las unidades de la cola han actuado una vez), cada casa bajo el control del jugador genera Dinero.  
• Coste de Mantenimiento: Las unidades regulares consumen una cantidad fija de dinero por ronda.  
• El Balance Neto: Al final de la ronda se ejecuta la fórmula: Ingresos (Casas) \- Mantenimiento (Ejército) \= Dinero Neto.  
• Penalización por Bancarrota: Si el balance es negativo y la tesorería llega a 0, las unidades entran en Hambruna, sufriendo un penalizador del \-50% en daño y velocidad por falta de suministros.  
• Producción: El dinero se gasta en las Bases/Fábricas para encargar nuevas unidades. Estas requieren X turnos (Tiempo de espera) en construirse y se añaden al final de la cola de iniciativa al completarse.

**4.1. Mitigación del Efecto Bola de Nieve (Snowball Effect)**

Para evitar que el jugador que capture las primeras casas domine la partida de forma injusta, se integran tres mecánicas de equilibrio dinámico:  
• Mantenimiento Progresivo: Cuantas más unidades activas tengas en el tablero, el coste de mantenimiento individual de todas tus tropas regulares aumenta un porcentaje (ej. \+5% de coste por cada unidad por encima de 5).  
• Impuesto de Suministro por Distancia: Capturar casas lejos de tu Base principal genera un coste de logística. Una casa en la frontera enemiga rinde hasta un 40% menos de dinero que una casa contigua a tu base, protegiendo al jugador acorralado.  
• Bono de Chatarra / Moral de Derrota: Al perder una unidad regular, se recupera una fracción pequeña de su coste en dinero. Además, las unidades aliadas supervivientes adyacentes ganan un pequeño bono de iniciativa por venganza.

**5\. 👥 Clasificación de Unidades, Progresión y Gestión de Campaña**

Unidades Regulares (Tropas de Línea):  
• Coste: Requieren Dinero y Tiempo de construcción.  
• Mantenimiento: Alto. Consumen recursos cada ronda.  
• Permanencia: Tienen Permadeath (muerte permanente). Si caen en el mapa, se pierden para siempre de la campaña.

Héroes y Unidades Especiales (Fuerzas de Élite):  
• Mantenimiento: 0\. No consumen recursos por ronda. Son líderes narrativos o recompensas únicas de misiones.  
• Habilidad Pasiva (Aura de Mando): Proyectan un bonus táctico (+10% de daño/defensa) a las 6 casillas hexagonales adyacentes.  
• Permanencia: No sufren muerte permanente. Si caen, quedan Heridos y no pueden desplegarse en el siguiente mapa mientras se recuperan.

Sistema de Veteranía (XP) y Persistencia:  
• Ganancia de XP: Las unidades ganan experiencia al combatir, recibiendo un gran bono si asestas el golpe de gracia (Last-hit). Rangos: Recluta (Nivel 1\) ➔ Veterano (Nivel 2\) ➔ Élite (Nivel 3).  
• Reserva de Veteranos: Al ganar una misión, los supervivientes se guardan en una lista persistente para la Fase de Despliegue del siguiente mapa.

Gestión de Suministros y Fatiga entre Misiones:  
• Puntos de Suministro Médicos: Al terminar una misión, las unidades heridas no se recuperan automáticamente al 100%. El jugador debe gastar parte del Dinero acumulado en la campaña para sanarlas antes de la próxima batalla.  
• Mecánica de Fatiga: Si una unidad veterana es desplegada consecutivamente durante 3 mapas seguidos, comenzará el siguiente escenario con una penalización en su velocidad de movimiento, obligando al jugador a rotar activamente sus tropas.

**⚔️ 6\. Sistema de Rasgos y Matriz de Sinergias**

Cada unidad posee uno o varios rasgos que configuran un sistema dinámico de fortalezas y debilidades.

El Triángulo de Combate Básico:  
• Infantería Ligera / Cortante: Hace un \+25% de daño a la Infantería a Distancia. Gana un \+20% de defensa si se guarnece dentro de una Casa.  
• Infantería a Distancia / Perforante: Hace un \+25% de daño a la Caballería / Unidades Pesadas.  
• Caballería / Unidades Pesadas: Hace un \+25% de daño a la Infantería Ligera en campo abierto.

Combinaciones y Sinergias:  
• Ataque Combinado (Flanqueo Colectivo): Si dos unidades de distinto rasgo se posicionan adyacentes a un mismo enemigo en el mapa hexagonal, sus rasgos se combinan, anulando los bonos defensivos del rival.  
• Unidades Híbridas:\*\* Mediante mejoras avanzadas se pueden desbloquear unidades con rasgos compuestos, como el Lancero Pesado (Infantería Ligera \+ Pesado) o el Jinete Arquero (Caballería \+ Distancia).

**🌓 7\. Sistema de Ciclo Ambiental y Climatología Dinámica**

Ciclo Día/Noche (Matriz de Coste de Movimiento):  
• Llanuras / Caminos: Coste Día: 1 PA \| Coste Noche: 1 PA. Paso seguro e ideal para desplazamientos rápidos.  
• Bosques: Coste Día: 1 PA \| Coste Noche: 2 PA. La oscuridad ralentiza el paso; la Caballería pierde sus ventajas aquí.  
• Montañas / Pantanos: Coste Día: 2 PA \| Coste Noche: 3 PA. Casi intransitables de noche; bloquean el avance de ejércitos.  
• Casas / Ciudades: Coste Día: 1 PA \| Coste Noche: 1 PA. Zonas iluminadas que mantienen el paso libre.

• Penalización Nocturna: De noche, el rango de ataque de las unidades a distancia se reduce en 1 o 2 hexágonos. Las unidades con el Rasgo Nocturno ignoran esto y ganan un \+15% de evasión/daño.  
• Efecto Iluminador: El Aura de Mando del Héroe actúa como una zona iluminada de noche, haciendo que los aliados adyacentes ignoren las penalizaciones ambientales.

Climatología Dinámica (Modificadores Temporales):  
• Niebla / Tormenta de Arena: Reduce la Línea de Visión (LoS) y el rango de ataque a distancia a un máximo de 1 hexágono para todas las unidades, permitiendo avances seguros de la infantería ligera.  
• Lluvia Intensa: Satura los hexágonos de Llanura, convirtiéndolos temporalmente en Pantanos (duplica su coste de movimiento). Las unidades pesadas y la caballería ven su movilidad mermada.  
• Nieve / Helada: Congela casillas de agua o pantano transformándolas en pasos firmes (coste 1 PA), pero penaliza la velocidad en los caminos principales.

**🗺️ 8\. Estructura de la Campaña y Misiones**

• El Mapa de Campaña (Overworld): Entre misiones, el jugador gestiona sus tropas en una interfaz global táctica sin hexágonos. Desde aquí accede a la Reserva de Veteranos, gasta los Puntos de Suministro Médicos e interactúa con rutas lineales o ramificadas.  
• Condiciones de Victoria Variables:\*\* Los mapas proponen objetivos diferentes para explotar las mecánicas añadidas:  
  \- Asedio (Dominación): Capturar y retener el 70% de las Casas durante 3 rondas antes de que azote un clima de Nieve.  
  \- Escolta / Extracción: Llevar al Héroe hasta un hexágono de fuga esquivando emboscadas en la Niebla de Guerra.  
  \- Supervivencia: Resistir 10 rondas globales en zonas elevadas (Colinas) aprovechando el Bono de Altura frente a oleadas masivas.

**🧠 9\. Arquitectura de la Inteligencia Artificial (IA Enemiga)**

Las unidades rivales toman decisiones tácticas automatizadas según tres perfiles psicológicos integrados:  
• Arquetipo Agresivo: Busca constantemente unidades aliadas vulnerables a su rasgo del triángulo de combate. De noche, prioriza emboscar y atacar desde coberturas de Bosque.  
• Arquetipo Defensivo / Guardián: Custodia hexágonos estratégicos como Casas o Colinas. No persigue tropas; solo ataca si una unidad aliada viola su Zona de Control (ZoC).  
• Arquetipo Estratega / Apoyo: Evita el cuerpo a cuerpo replegándose a zonas elevadas si es amenazado. Intenta posicionarse de forma inteligente para activar los bonos de Flanqueo Colectivo junto a los activos agresivos.

**🎨 10\. Dirección de Arte e Integración de IA**

• Estilo Estilizado: Arte de fantasía o ciencia ficción con bordes muy definidos (estilo figuras de juego de mesa), evitando el fotorrealismo.  
• Fichas Estáticas: Las unidades se generan sobre fondos planos para recortar su transparencia. El juego altera su posición en el tablero y utiliza marcos, medallas e iconos dibujados por código para denotar su nivel, rasgos o si es un Héroe.  
• Módulos de Terreno: Los hexágonos de mapa se diseñan de forma simétrica e individual con un borde de piedra o metal unificado. De este modo, encajan a la perfección como azulejos sin necesidad de programar transiciones complejas.  
• Atmósfera Dinámica por Código: Para el ciclo de noche o los climas (lluvia/niebla), el motor aplica filtros de color (tint) y capas de partículas semitransparentes generadas por código sobre los gráficos estáticos de la IA.

**🛠️ 11\. Experiencia de Usuario e Interfaz Dinámica (UX)**

• Previsualización Determinista: Antes de confirmar un ataque o un movimiento con los PA, el juego debe mostrar de forma visual y exacta el daño estimado que harás, el daño de contraataque que recibirás y si la acción activará un Ataque Combinado con aliados adyacentes.  
• Filtros de Mapa (Overlays): Diseñar el juego pensando en botones de acceso rápido que limpien el mapa para mostrar datos específicos:  
  \- Tecla G: Muestra solo la rejilla hexagonal pura y resalta las zonas elevadas (Colinas).  
  \- Tecla V: Resalta el Rango de Visión real y la Niebla de Guerra actual.  
  \- Tecla E: Tiñe los hexágonos según quién recibe los ingresos de las casas de esa zona.

**🛡️ 12\. Mecánicas de Interrupción: Estado de Guardia (Overwatch)**

• El Estado de Guardia: Una unidad puede gastar sus 2 PA en su turno para quedarse en modo "Guardia" apuntando a una dirección o sector del mapa hexagonal.  
• La Interrupción: Si una unidad enemiga entra en su rango o viola su Zona de Control (ZoC) durante su activación individual, la unidad en guardia congela temporalmente el turno enemigo, ejecuta un ataque reactivo y, si el enemigo sobrevive, este continúa su marcha.

**🚫 13\. Prevención de Bloqueos Críticos (Softlocks)**

• Misiones de Escaramuza de Emergencia: Si el jugador empieza un mapa con tan poco dinero y tantas unidades fatigadas o heridas que es matemáticamente imposible avanzar, el mapa de campaña habilitará misiones secundarias infinitas de "Escaramuza de Suministros" generadas proceduralmente para recolectar recursos.  
• Licenciar Tropas: El jugador puede desmantelar o licenciar voluntariamente unidades veteranas de su reserva a cambio de un reembolso directo en Dinero o Puntos Médicos para poder rearmar su estrategia.

**🛠️ 14\. Arquitectura Técnica y Stack en Rust**

• Motor Base y Sistema Core: Bevy. Su arquitectura ECS nativa gestiona de forma ultra-eficiente todas las entidades en la cuadrícula y sus múltiples componentes mutables (Vida, Mantenimiento, Rasgos, Fatiga, Iniciativa).  
• Cálculo Hexagonal: Módulo matemático propio basado en almacenamiento de datos e índices matriciales cúbicos (q, r, s) para vecindad directa y Línea de Visión (LoS).  
• Algoritmo de Trayectorias: Librería pathfinding (Algoritmo A\*). Se conecta con los sistemas de Bevy para recalcular dinámicamente el coste de paso de los hexágonos según el Clima, el Ciclo Diario y el tipo de Terreno.  
• Persistencia de Partidas: Librerías serde \+ ron (Rusty Object Notation) para estructurar y exportar de forma legible por texto los ficheros de salvado de la Campaña, Reserva de Veteranos y Puntos Médicos.