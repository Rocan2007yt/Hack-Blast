# Hack Blast

Puzzle estilo Block Blast, reescrito en **Rust** con [macroquad](https://github.com/not-fl3/macroquad).

Tablero 8x8, 3 piezas a la vez, limpiar filas y columnas, combos y 3 modos de juego. Estilo neón Hackboy: fondo negro, verde lima, morado, cian, rosa y amarillo.

> **¿Por qué macroquad y no otro motor?** Es un crate 2D pequeño, sin editor ni dependencias pesadas, con la misma API para Windows, Linux y Android (vía `cargo-apk`). Para un puzzle 2D como este no hace falta Unity ni Godot: macroquad compila rápido, el binario es un solo archivo y el código de dibujo/entrada es el mismo en las tres plataformas. Esa es la razón documentada del cambio respecto a la versión web en JavaScript.

## Cómo se juega

- Arrastra una pieza de la bandeja al tablero (con ratón o con el dedo). La pieza flota por encima del dedo para que no te la tape y se ve en blanco dónde va a caer.
- Al soltar, la pieza se engancha sola al hueco válido más cercano: no hay que acertar la casilla exacta.
- Alternativa: toca una pieza y luego toca el tablero; el tablero brilla en verde mientras hay una pieza seleccionada.
- Cuando completas una fila o columna entera, se limpia y sumas puntos.
- La partida termina cuando ninguna de las 3 piezas cabe en el tablero, o cuando se acaba el tiempo en Contrarreloj.
- **«Jugar otra vez»** inicia una partida nueva de verdad: tablero vacío, puntos a cero y 3 piezas nuevas. El récord se conserva.

## Puntos

| Acción | Puntos |
| --- | --- |
| Cada bloque colocado | 10 |
| Limpiar 1 línea | 100 |
| Limpiar 2 líneas a la vez | 300 |
| Limpiar 3 o más líneas a la vez | 600 |

Limpiar líneas en jugadas seguidas activa el combo: x2, x3 (máximo x3). El combo se reinicia si colocas una pieza sin limpiar nada.

## Modos

1. **Clásico**: infinito, hasta que no quepa ninguna pieza.
2. **Reto diario**: la misma secuencia de piezas para todos cada día (semilla = fecha UTC). Vuelve cada día a por un reto nuevo.
3. **Contrarreloj 2 min**: 2 minutos para hacer el máximo de puntos.

## Récord

El récord máximo se guarda en un archivo `best.txt` junto al juego (en Android, en el almacenamiento interno de la app). Sobrevive entre partidas y entre ejecuciones, y solo cambia cuando lo superas.

## Sonido

La versión 0.1.0 **no tiene sonido**. La versión web sí tenía efectos, pero en Rust habría que empaquetar archivos de audio y complicaba el primer build de Android; se deja para una versión posterior. El juego es totalmente jugable sin él.

## Descargar (releases)

Cada tag `v*` genera una [Release](https://github.com/Rocan2007yt/Hack-Blast/releases) con:

- `hack-blast.exe` — Windows 64 bits.
- `hack-blast.apk` — Android (ARM64).

### Windows (.exe)

1. Descarga `hack-blast.exe` de la última release.
2. Haz doble clic para jugar. No necesita instalación.

> **Advertencia SmartScreen:** el `.exe` no está firmado con un certificado de pago, así que Windows SmartScreen puede mostrar «Windows protegió su PC» la primera vez. Pulsa «Más información» → «Ejecutar de todas formas». Es el ejecutable compilado desde este mismo repositorio por GitHub Actions; si no te fías, compílalo tú mismo con los pasos de abajo.

### Android (.apk)

El APK es una build **debug, sin firmar**, pensada para instalar por *sideload* (no está en Google Play).

1. Descarga `hack-blast.apk` en el móvil.
2. Activa la instalación desde orígenes desconocidos: Ajustes → Seguridad → permitir instalar apps desconocidas para el navegador o el gestor de archivos que uses (en Android moderno te lo pide el propio sistema al abrir el APK).
3. Abre el APK e instala. Para actualizar, descarga el APK nuevo e instálalo encima.

## Compilar desde el código

Necesitas Rust estable (https://rustup.rs).

```bash
# Linux / Windows
cargo build --release
./target/release/hack-blast        # Linux
target\release\hack-blast.exe      # Windows
```

```bash
# Tests de la lógica del juego
cargo test
```

### Android (desde Linux)

```bash
rustup target add aarch64-linux-android
cargo install cargo-apk
# Con ANDROID_HOME y ANDROID_NDK_HOME configurados:
cargo apk build
```

En GitHub Actions esto lo hace el workflow `.github/workflows/release.yml` al crear un tag `v*`.

## Desarrollo

```text
src/
  main.rs   Interfaz con macroquad: menú, tablero, arrastre/táctil, vista previa
  game.rs   Lógica pura: tablero, piezas, puntuación, combos, modos, récord
```

Licencia MIT. Hecho por RocanStudio.
