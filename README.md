# Lab 2 - Conway's Game of Life

Implementación en Rust y raylib del autómata celular de Conway usando un framebuffer de 160 x 100 que se escala a una ventana de 1280 x 800. Cada celda del juego corresponde a un píxel del framebuffer.

![Demostración del juego](demo.gif)

## Ejecutar

```powershell
cargo run --release
```

Controles:

- `Espacio`: pausar o reanudar.
- `N`: avanzar una generación mientras está pausado.
- `R`: reiniciar el patrón inicial.
- `Esc`: cerrar la ventana.

## Implementación

- Se usa la función equivalente a `point` (`Image::draw_pixel`) para pintar cada célula en el framebuffer.
- El framebuffer no se limpia entre frames: cada célula se vuelve a pintar en blanco/verde si vive y azul oscuro si muere.
- Las orillas se conectan entre sí (topología toroidal), por lo que un organismo que sale por una orilla reaparece por la opuesta.
- El patrón inicial es una exhibición distribuida de bloques, colmenas, loaf, blinker, toad, beacon, pulsar compacto, glider, LWSS y semillas densas que evolucionan en conjunto.

## Crear el GIF de demostración

El GIF incluido reproduce la misma lógica de Game of Life y puede regenerarse así:

```powershell
cargo run --release --features gif-demo --bin make_demo_gif
```
