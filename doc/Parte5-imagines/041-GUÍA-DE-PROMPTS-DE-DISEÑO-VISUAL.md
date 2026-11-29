# 🎨 GUÍA DE PROMPTS DE DISEÑO VISUAL PARA HEX-TACTICS

Este documento reúne una estructura profesional de **Prompts de Ingeniería Visual** para generar activos 2D consistentes (losetas hexagonales de terreno, fichas de unidades e iconos de interfaz) mediante herramientas de IA generativa. Mantiene una misma paleta de colores, iluminación cenital y perspectiva táctica para que todos los recursos encajen entre sí en **Bevy 0.15+**.

---

## 🧠 Anatomía de un Prompt Coherente para Juegos Tácticos

Para evitar que cada activo parezca sacado de un juego distinto, todo prompt debe incluir siempre **5 bloques fijos**:

1. **Sujeto y Rol:** Qué elemento exacto necesitamos (ej. *loseta hexagonal de bosque*, *caballero comandante*).
2. **Perspectiva y Encuadre:** Vista cenital ligeramente inclinada (`top-down tactical RPG view`, `centered single asset`), vital para que encaje en la cuadrícula hexagonal.
3. **Estilo Artístico Fijo:** Define una estética única para todo el proyecto (ej. `crisp 2D hand-painted vector illustration`, `clean outlines`, `Into the Breach and Fire Emblem Heroes style`).
4. **Iluminación y Paleta:** Luz uniforme desde arriba (`soft top-left directional lighting`) sin sombras proyectadas largas que invadan hexágonos vecinos.
5. **Aislamiento de Fondo:** Indicar `isolated on solid pure white background` (o magenta `#FF00FF`) para eliminar el fondo en **GIMP**, **Krita** o **Photopea** con un solo clic y exportarlo como `.png` transparente.

---

## 🗺️ 1. Prompts para Losetas Hexagonales (`Pointy-Top`)

> **Terreno prehecho (048):** las losetas de Llanura y Montaña pueden salir directamente del **Kenney Hexagon Pack** (CC0, tiles pointy-top de 120×140 px, mismo estilo que estos prompts). En ese caso los prompts de esta sección se usan solo para lo que Kenney **no** cubre: **agua**, losetas de **bosque** completas y variantes propias. Ver `048-INTEGRACION-DE-ASSETS-KENNEY-HEXAGON-PACK.md`.

Usa estos prompts para generar los 4 terrenos principales de `TipoTerreno` (recuerda recortarlos con proporción `138 x 160 px` antes de guardarlos en `assets/sprites/`):

* **Llanura (`hex_llanura.png`):**
  ```text
  Single pointy-top hexagonal game tile of lush green meadow plains with subtle wildflowers and small pebbles, top-down 2D tactical strategy game asset, crisp hand-painted vector art style, clean dark outlines, soft daylight, isolated on solid pure white background, no text, no drop shadow --ar 7:8
  ```

* **Bosque (`hex_bosque.png`):**
  ```text
  Single pointy-top hexagonal game tile of dense pine and oak forest trees with mossy ground, top-down 2D tactical strategy game asset, crisp hand-painted vector art style, clean dark outlines, rich emerald green palette, soft daylight, isolated on solid pure white background, no text, no drop shadow --ar 7:8
  ```

* **Montaña (`hex_montana.png`):**
  ```text
  Single pointy-top hexagonal game tile of rugged rocky mountain peaks with grey stone cliffs and snow-dusted tips, top-down 2D tactical strategy game asset, crisp hand-painted vector art style, clean dark outlines, soft daylight, isolated on solid pure white background, no text, no drop shadow --ar 7:8
  ```

* **Agua (`hex_agua.png`):**
  ```text
  Single pointy-top hexagonal game tile of deep turquoise river water with gentle stylized white ripples, top-down 2D tactical strategy game asset, crisp hand-painted vector art style, clean dark outlines, soft daylight, isolated on solid pure white background, no text, no drop shadow --ar 7:8
  ```

---

## 🛡️ 2. Prompts para Unidades y Tropas (`64 x 64 px`)

Genera los personajes centrados y de cuerpo entero (o estilo chibi táctico) con colores de equipo claramente diferenciados (**Azul/Dorado** para aliados, **Rojo/Hierro oscuro** para enemigos):

* **Comandante Aliado — Infantería (`comandante.png`):**
  ```text
  2D tactical RPG character sprite of a heroic knight commander holding a steel broadsword and royal blue kite shield with gold trim, centered full body, slight top-down 3/4 view, crisp hand-painted vector game art, bold clean outlines, vibrant colors, isolated on solid pure white background, no shadow --ar 1:1
  ```

* **Arquero Explorador Aliado — Distancia (`arquero.png`):**
  ```text
  2D tactical RPG character sprite of an agile forest ranger archer aiming a wooden longbow with a green hooded cloak and blue scarf, centered full body, slight top-down 3/4 view, crisp hand-painted vector game art, bold clean outlines, vibrant colors, isolated on solid pure white background, no shadow --ar 1:1
  ```

* **Guerrero Orco Enemigo (`orco.png`):**
  ```text
  2D tactical RPG character sprite of a fierce orc warrior wielding a jagged iron battleaxe with crimson shoulder armor, centered full body, slight top-down 3/4 view, crisp hand-painted vector game art, bold clean outlines, vibrant colors, isolated on solid pure white background, no shadow --ar 1:1
  ```

* **Arquero Esqueleto Enemigo (`arquero_esqueleto.png`):**
  ```text
  2D tactical RPG character sprite of an undead skeleton archer wearing tattered dark red hood and holding a bone bow, centered full body, slight top-down 3/4 view, crisp hand-painted vector game art, bold clean outlines, vibrant colors, isolated on solid pure white background, no shadow --ar 1:1
  ```

---

## ⚡ 3. Flujo Rápido de Postprocesado antes de Bevy

1. **Quitar el fondo blanco:** Abre la imagen generada en **Photopea** (web gratuita) o **GIMP**, selecciona la herramienta *Varita Mágica* (`Tolerancia: 25`), haz clic en el fondo blanco y pulsa `Suprimir` (`Delete`).
2. **Recortar bordes sobrantes:** Usa *Imagen -> Recortar al contenido* (*Trim*) para que el sprite ocupe exactamente el área visible sin márgenes vacíos que desalineen la ficha respecto a su barra de vida.
3. **Exportar como PNG:** Guarda el archivo en `assets/sprites/` con compresión estándar PNG-24/32 y canal alfa activo.
