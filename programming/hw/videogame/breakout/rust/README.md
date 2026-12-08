# Breakout

## Requisitos

- Rust
- OpenGL 3.3
- Linux con X11 o Wayland (Mesa)

## Compilar y ejecutar

```bash
cargo run --release
```

## Controles

| Tecla / acción | Efecto |
| --- | --- |
| Ratón | Mover la pala |
| Flechas / A-D | Mover la pala con teclado |
| Espacio / clic | Lanzar la bola, empezar o reiniciar |
| P | Pausa |
| R | Reiniciar la partida |
| Esc | Salir |

## Niveles

Cada muro superado genera un nivel procedural nuevo.

## Ejecución

```bash
# Reproducir un nivel concreto
cargo run --release -- --seed 12345
```

Las pruebas cubren el muro de referencia, la generación procedural, los rebotes,
la puntuación, la pérdida de vidas, el avance de nivel y la pausa.
