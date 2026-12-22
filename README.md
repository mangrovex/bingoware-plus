# Bingoware Plus

Aplicación de escritorio para bingo de 75 bolas (no loto): genera tablas, las imprime en PDF,
saca las bolas y verifica qué tablas del conjunto generado ganan. Una figura termina
cuando registras la tabla que cantó bingo; si cantan varias a la vez, se sortea el premio y las demás reciben consuelo. Hecha con Tauri 2 y Rust.

## Compilar en macOS

Requisitos, una sola vez:

```bash
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # Rust
```

No hace falta Node ni npm. Para probar la aplicación, en esta carpeta:

```bash
cd src-tauri
cargo run
```

Para crear `Bingoware Plus.app` y el `.dmg`, instala una vez la herramienta de Tauri y compila:

```bash
cargo install tauri-cli --version "^2" --locked
cargo tauri build
```

Las pruebas del núcleo se ejecutan con `cargo test`.

El resultado queda en `src-tauri/target/release/bundle/`. En Windows y Linux son los mismos comandos,
con los requisitos de https://tauri.app/start/prerequisites/. Cada sistema compila su propio instalador.

## Las dos pantallas

- **Principal:** para quien dirige. Bolillero, bolas, tablas ganadoras, sorteo del premio y verificación de una tabla.
- **Del público:** se abre con «Abrir pantalla del público». Solo muestra el bolillero y las bolas. Con un proyector o
  segundo monitor aparece ahí a pantalla completa. Doble clic o la tecla F alternan la pantalla completa; Esc sale.

## Estructura

| Ruta | Contenido |
|---|---|
| `src-tauri/src/bingo.rs` | Tablas, figuras, sorteo y ganadoras |
| `src-tauri/src/diseno.rs` | Diseños de tabla |
| `src-tauri/src/canto.rs` | Dichos de las 75 bolas |
| `src-tauri/src/pdf.rs` | PDF A4 |
| `src-tauri/src/importar.rs` | Lector de `set.X.dat` de Bingoware 1.5 (PHP) |
| `src-tauri/src/almacen.rs` | Series y partidas en disco |
| `src-tauri/src/lib.rs` | Comandos que llama la interfaz |
| `ui/app.js` | Pantalla de quien dirige |
| `ui/voz.js` | Canto con la voz del sistema |
| `ui/publico.js` | Pantalla del público |
| `openspec/` | Especificación; cada prueba cita su COMP |

En macOS los datos se guardan en `~/Library/Application Support/com.mangrovex.bingoware/`.
Copia esa carpeta para respaldarlos: sin la serie guardada no se pueden verificar las tablas impresas.

Reescritura desde cero, inspirada en Bingoware 1.5 de Frédéric Demers (2003). No usa su código ni sus gráficos.

## Licencia

Copyright (C) 2026 Manuel Vega Ulloa

Bingoware Plus es software libre: puedes usarlo, modificarlo y distribuirlo según la GNU Affero General Public License,
versión 3 o posterior (ver `LICENSE`). Se distribuye sin ninguna garantía. Quien lo distribuya, o lo modifique y lo ofrezca
por red, debe entregar también el código fuente correspondiente.

La tipografía Archivo se distribuye con licencia SIL OFL (`ui/archivo-LICENSE.txt`).
