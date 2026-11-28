# 📦 EXPORTAR UN BINARIO DE DISTRIBUCIÓN (`cargo build --release`) EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla el proceso para compilar, optimizar y empaquetar **Hex-Tactics** como una aplicación independiente lista para compartir o distribuir en cualquier ordenador, sin necesidad de que el usuario final tenga instalado **Rust**, **Cargo** ni el código fuente.

---

## 🧠 ¿Por qué compilar en modo `--release` y qué archivos necesita el ejecutable?

* **Máximo Rendimiento y Menor Tamaño (`--release`):** Durante el desarrollo (`cargo run`), Cargo genera ejecutables sin optimizar que incluyen información de depuración y pueden ocupar cientos de megabytes. Al compilar con `--release`, el compilador **LLVM** aplica optimizaciones agresivas (`opt-level = 3`), duplicando o triplicando los FPS y reduciendo drásticamente el peso del binario.
* **Desactivar el Enlazado Dinámico (`dynamic_linking`):** Si activaste la característica `dynamic_linking` de Bevy para acelerar las compilaciones mientras programabas, **debes quitarla** antes de generar la versión final. De lo contrario, el ejecutable buscará librerías `.dll` o `.so` externas en el sistema del usuario y fallará al abrirse.
* **La Regla de Oro de la Carpeta `assets/`:** Bevy **no incrusta** los archivos de sonido (`.ogg`) ni fuentes dentro del binario compilado. El ejecutable busca en tiempo de ejecución una carpeta llamada `assets/` situada exactamente en el **mismo directorio** donde se encuentra el programa.

---

## 🛠️ 1. Perfil de Optimización Final en `Cargo.toml`

Antes de compilar, añade un bloque `[profile.release]` al final de tu `Cargo.toml` para activar la optimización global entre módulos (**LTO**) y eliminar símbolos innecesarios (`strip`), logrando un binario compacto y veloz:

```toml
[package]
name = "hex_tactics"
version = "0.1.0"
edition = "2021"

[dependencies]
# Asegúrate de NO incluir "dynamic_linking" en la versión de distribución
bevy = "0.15"
serde = { version = "1.0", features = ["derive"] }
ron = "0.8"
rand = "0.8"

[profile.release]
opt-level = 3        # Máxima velocidad de ejecución
lto = "thin"         # Optimización entre todos los módulos del proyecto y Bevy
codegen-units = 1    # Permite al compilador optimizar todo el binario en bloque
strip = true         # Elimina símbolos de depuración para reducir el tamaño del archivo
```

---

## ⚙️ 2. Compilar y Empaquetar la Carpeta de Distribución

Abre la terminal en la raíz de tu proyecto (`hex_tactics/`) y ejecuta el comando de compilación optimizada:

```bash
cargo build --release
```

Una vez finalizada la compilación (tardará un par de minutos la primera vez), Cargo habrá generado el ejecutable final dentro de `target/release/`:
* **En Windows:** `target\release\hex_tactics.exe`
* **En Linux / macOS:** `target/release/hex_tactics`

### Estructura Final del Paquete Listo para Compartir

Crea una carpeta limpia (por ejemplo `HexTactics_v1.0/`) y copia dentro **únicamente** el ejecutable compilado y la carpeta `assets/`:

```text
HexTactics_v1.0/
├── hex_tactics.exe          # (o hex_tactics en Linux/macOS)
└── assets/                  # Carpeta obligatoria junto al ejecutable
    └── audio/
        ├── musica_batalla.ogg
        ├── paso.ogg
        ├── espada.ogg
        ├── flecha.ogg
        ├── curacion.ogg
        └── victoria.ogg
```

*(Nota: El archivo `campana_guardada.ron` **no** hace falta incluirlo; el juego lo creará automáticamente junto a `hex_tactics.exe` la primera vez que el jugador pulse `F5` o gane una batalla).*

---

## 🎮 3. Ejemplos Prácticos de Empaquetado por Sistema Operativo

* **Empaquetado rápido desde terminal en Windows (PowerShell):**
  ```powershell
  cargo build --release
  New-Item -ItemType Directory -Force -Path ".\dist\HexTactics_v1.0"
  Copy-Item ".\target\release\hex_tactics.exe" ".\dist\HexTactics_v1.0\"
  Copy-Item -Recurse ".\assets" ".\dist\HexTactics_v1.0\assets"
  Compress-Archive -Path ".\dist\HexTactics_v1.0\*" -DestinationPath ".\dist\HexTactics_v1.0_Windows.zip" -Force
  ```
* **Empaquetado rápido desde terminal en Linux / macOS (Bash/Zsh):**
  ```bash
  cargo build --release
  mkdir -p dist/HexTactics_v1.0
  cp target/release/hex_tactics dist/HexTactics_v1.0/
  cp -r assets dist/HexTactics_v1.0/
  cd dist && zip -r HexTactics_v1.0_Linux.zip HexTactics_v1.0/
  ```
* **Verificación antes de enviar el `.zip`:** Descomprime el archivo generado en una carpeta temporal distinta (por ejemplo en el Escritorio) y haz doble clic en `hex_tactics.exe`. Si ves el tablero hexagonal procedural, escuchas la música ambiental con *Fade In* y puedes guardar con `F5`, tu paquete de distribución es **100 % autónomo** y está listo para publicarse.
