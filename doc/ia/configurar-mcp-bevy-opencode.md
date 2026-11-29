# Configuración de servidores MCP de Bevy en OpenCode

Guía rápida para conectar los servidores MCP de **Bevy** en **OpenCode**, permitiendo que los modelos de IA consulten la documentación exacta según tu versión instalada e inspeccionen tu juego en tiempo real.

---

## 1. Instalar los servidores MCP en tu sistema

Abre tu terminal e instala los binarios mediante `cargo`:

```bash
# 1. Documentación, guías de migración y API exacta por versión (0.15 a 0.20+)
cargo install bevy-manual-mcp

# 2. (Opcional) Inspección y control del juego en ejecución vía Bevy Remote Protocol
cargo install bevy_brp_mcp
```

> **Nota:** Asegúrate de tener `~/.cargo/bin` añadido en tu variable de entorno `PATH` para que OpenCode pueda encontrar ambos ejecutables.

---

## 2. Configurarlos en `opencode.jsonc`

Registra los servidores locales en tu archivo de configuración global (`~/.config/opencode/opencode.jsonc`) o en la raíz de tu proyecto (`opencode.jsonc`):

```jsonc
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "servers": {
      "bevy-manual": {
        "type": "local",
        "command": ["bevy-manual-mcp"]
      },
      "bevy-brp": {
        "type": "local",
        "command": ["bevy_brp_mcp"],
        // Ponlo en true cuando no estés depurando el juego en vivo para ahorrar contexto
        "disabled": false
      }
    }
  }
}
```

---

## 3. Preparar tu proyecto Bevy (solo si usas `bevy-brp`)

Para que OpenCode pueda inspeccionar entidades, componentes o lanzar tu juego con `bevy_brp_mcp`, activa la feature `bevy_remote` en tu `Cargo.toml` y registra los plugins HTTP/Remote en `src/main.rs`:

### `Cargo.toml`

```toml
[dependencies]
bevy = { version = "0.20", features = ["bevy_remote"] }
```

### `src/main.rs`

```rust
use bevy::prelude::*;
use bevy::remote::RemotePlugin;
use bevy::remote::http::RemoteHttpPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins((RemotePlugin::default(), RemoteHttpPlugin::default()))
        .run();
}
```

---

## 4. Verificar la conexión y optimizar el contexto

1. Abre una terminal en la carpeta de tu proyecto Rust e inicia `opencode`.
2. Ejecuta el comando `/mcps` dentro del chat de OpenCode para comprobar que `bevy-manual` y `bevy-brp` aparecen conectados.
3. **Optimización para modelos locales (como Qwen):** Cada servidor MCP inyecta definiciones de herramientas en la ventana de contexto. Mantén activo `bevy-manual` mientras desarrollas y deja `bevy-brp` en `"disabled": true` hasta el momento en que necesites depurar entidades en vivo.
