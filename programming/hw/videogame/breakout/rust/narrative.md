# Descripción narrativa de la ejecución

## 1. Inicio del proceso y configuración

La ejecución comienza en `main()`. En esta fase intervienen principalmente componentes propios de Rust y componentes generados a propósito para la configuración. `Args::parse()` recorre `std::env::args()` mediante un iterador y construye una estructura `Args` con valores por defecto. La semilla inicial se obtiene con `SystemTime::now().duration_since(UNIX_EPOCH)`; el resultado se convierte a `u64` y, si la lectura del reloj falla, se sustituye por `1`. Esta semilla no proviene de OpenGL ni de una biblioteca externa: es un dato de ejecución que alimentará el generador pseudoaleatorio del juego.`Args` almacena también el modo de muro (`reference`), la ruta de captura, el número de fotogramas antes de salir y el tamaño lógico de la ventana. El análisis de argumentos usa tipos estándar de Rust (`String`, `Option<String>`, `u32`, tuplas) y control de flujo por `match`; no hay un analizador externo. La validación es explícita: el tamaño de ventana solo se acepta si cumple el formato `ANCHOxALTO` y supera 320×240 píxeles.A continuación se crea el bucle de eventos de `winit` con `EventLoop::new()?`. El operador `?` propaga errores de inicialización como `Result`, mecanismo de Rust para hacer visible el fallo. Se fija `ControlFlow::Poll`, lo que solicita iteraciones continuas del bucle en lugar de espera pasiva. Después se construye `App::new(args)`. En este punto todavía no existe contexto OpenGL: el campo `gl` es `Option<GlState>` con valor `None`. La opción expresa, en el sistema de tipos, que los recursos gráficos pueden estar ausentes durante parte del ciclo de vida.

La construcción de `App` crea inmediatamente el estado del juego con `Game::new(seed, reference)`. Esta llamada conecta configuración de arranque y componentes de dominio.

## 2. Construcción del estado inicial del juego

`Game::new()` instancia `Rng::new(seed)`, un generador xorshift64 definido en `levels.rs`. El generador es un componente generado a propósito: su estado es un único `u64`. La semilla se transforma con una multiplicación modular y una operación XOR con una constante; si el resultado es cero, se reemplaza por uno para evitar el estado absorbente del xorshift. Los métodos `next_u64`, `next_f32`, `chance` y `below` derivan números pseudoaleatorios de ese estado mutable. La mutabilidad está controlada por Rust: `generate()` recibe `&mut Rng`, por lo que solo una rutina puede avanzar el generador en cada momento.

La selección del muro depende de `reference`. Si el modo es de referencia, `levels::reference()` construye una máscara fija de 10 columnas por 5 filas y la convierte en `Vec<Brick>`. Si el modo es procedural, `levels::generate(&mut Rng)` produce la máscara. El generador aplica reglas de diseño codificadas:

- La fila superior recibe un patrón almenado según una paridad aleatoria y puede mutar una celda con probabilidad 0.7.
- Las filas inferiores se generan por mitad y se reflejan, con densidades decrecientes.
- Las filas 3 y 4 pueden retranquearse desde los extremos.
- `ensure_min()` garantiza un mínimo de ladrillos por fila, recorriendo columnas en orden centro-hacia-afueras.

`make_bricks()` traduce la máscara booleana a objetos `Brick`. Cada `Brick` recibe posición, tamaño, color, puntuación y `alive = true`. La asignación de color y puntos depende de la fila: verde y 30 puntos en filas 0–1, blanco y 20 puntos en filas 2–3, gris y 10 puntos en fila 4. Estas constantes geométricas y cromáticas proceden de `consts.rs`; no son valores calculados por OpenGL, sino parámetros de dominio fijados en compilación.

Con el muro disponible, `Game` inicializa la bola, la pala, la puntuación, las vidas, el nivel, la velocidad base y los acumuladores temporales. `reset_ball()` coloca la bola sobre la pala. El estado inicial es `Phase::Ready`. La enumeración `Phase` es un tipo de Rust que codifica los estados válidos y, cuando corresponde, transporta un temporizador (`LifeLost(f32)`, `LevelClear(f32)`).

## 3. Creación de ventana y contexto gráfico

Al iniciar el bucle, `winit` invoca `ApplicationHandler::resumed()`. Este método solo actúa si `self.gl` es `None`. La inicialización gráfica se delega a `init_gl()`.

Aquí aparece la frontera entre componentes de plataforma, OpenGL y Rust. `winit` define los atributos de ventana (`Window::default_attributes()`): título, tamaño lógico, tamaño mínimo, capacidad de redimensionado y ausencia de transparencia. `glutin_winit::DisplayBuilder` combina la ventana con una plantilla de configuración OpenGL (`ConfigTemplateBuilder::new().with_alpha_size(0)`). La función `pick_config()` recibe un iterador de configuraciones y selecciona la de menor número de muestras mediante `reduce`; la elección se hace en código Rust sobre objetos de configuración de glutin.

Después se obtiene un identificador nativo de ventana (`raw_window_handle`) y se construyen atributos de contexto para OpenGL 3.3 core. La creación del contexto y de la superficie ocurre dentro de bloques `unsafe`, porque implica llamadas a interfaces gráficas de bajo nivel cuyas invariantes no pueden ser verificadas por el compilador. Rust delimita esas operaciones, pero no garantiza por sí mismo la correctitud de la API gráfica; la responsabilidad se concentra en el uso correcto de `glutin`/OpenGL.

Una vez creado el contexto no actual, se construyen los atributos de superficie a partir de la ventana (`build_surface_attributes`) y se crea una `Surface<WindowSurface>`. Luego `make_current()` convierte el contexto en actual sobre esa superficie. Se intenta activar sincronización vertical con `SwapInterval::Wait(1)`. El resultado se descarta con `let _ = ...`, de modo que la ausencia de vsync no interrumpe la ejecución.

Con el contexto activo, se crea `Renderer::new(&gl_config.display())`. Este constructor carga OpenGL mediante `glow::Context::from_loader_function_cstr`, pasando un cierre que resuelve direcciones de función desde el display de glutin. El cierre es un mecanismo de Rust; la resolución de símbolos y las funciones obtenidas pertenecen a la interfaz OpenGL.

## 4. Inicialización del renderizador

`Renderer::new()` compila dos shaders GLSL 330. El shader de vértices recibe posición y color, aplica un uniforme `u_canvas` y transforma coordenadas del lienzo a coordenadas normalizadas de dispositivo. La transformación invierte el eje vertical para adaptar el origen superior izquierdo del juego al sistema de OpenGL. El shader de fragmentos devuelve el color interpolado.

La compilación y el enlace se realizan con llamadas OpenGL (`create_shader`, `shader_source`, `compile_shader`, `create_program`, `attach_shader`, `link_program`). El estado de compilación se consulta y, ante fallo, se lee el log y se produce un `panic!`. Este patrón combina diagnóstico de OpenGL con el mecanismo de fallo de Rust.

El renderizador crea un VAO y un VBO. El VAO almacena la descripción de atributos; el VBO almacena los vértices. Se define un atributo de posición (dos `f32`) y uno de color (cuatro `f32`), con stride igual al tamaño de `Vertex`. La estructura `Vertex` está marcada como `#[repr(C)]` y deriva `Pod` y `Zeroable`; por tanto, su disposición en memoria es compatible con una copia directa a la GPU.

También se configura estado global de OpenGL: mezcla alfa habilitada (`SRC_ALPHA`, `ONE_MINUS_SRC_ALPHA`) y prueba de profundidad deshabilitada. El renderizador conserva en CPU un `Vec<Vertex>` con capacidad inicial para 4096 vértices; este vector actúa como lote de dibujo inmediato. La propiedad de los objetos gráficos queda en `Renderer`, y `Drop` los elimina cuando el renderizador sale de ámbito.

## 5. Bucle de eventos y adquisición de entrada

Tras la inicialización, el control queda en `event_loop.run_app(&mut app)?`. `App` implementa `ApplicationHandler`, rasgo de `winit` que define los puntos de entrada del bucle. El bucle genera eventos de ventana y el sistema los despacha a `window_event()`.

La conversión de entrada es un trabajo de adaptación entre plataforma y dominio:

- `CloseRequested` termina el bucle.
- `Resized` actualiza la superficie OpenGL mediante `resize_surface()` cuando el tamaño es válido.
- `CursorMoved` recibe coordenadas de ventana en `f64`; `Renderer::screen_to_canvas()` las transforma a coordenadas del lienzo lógico usando el viewport actual. El resultado se entrega a `Game::set_pointer()`.
- `MouseInput` izquierdo en estado presionado se interpreta como acción primaria y llama a `Game::on_primary()`.
- `KeyboardInput` distingue pulsación y repetición. `A` o flecha izquierda activan movimiento izquierdo; `D` o flecha derecha, movimiento derecho; Espacio lanza, reanuda o reinicia según el estado; `P` alterna pausa; `R` reinicia; `Esc` sale.
- `Focused(false)` delega en `pause_on_focus_loss()`.

La interpretación de teclas usa `PhysicalKey::Code` y `match`, lo que evita dependencias del diseño de teclado para las acciones de juego. El juego no consulta dispositivos; recibe métodos semánticos. Esta separación reduce el acoplamiento entre `winit` y la simulación.

Después de cada evento de ventana se actualiza la visibilidad del cursor. `Game::should_show_cursor()` devuelve verdadero en pausa o en `GameOver`; `App` compara con el estado anterior para evitar cambios redundantes.

## 6. Ritmo temporal y actualización de la simulación

Cuando no hay eventos pendientes, `about_to_wait()` solicita un redibujado. El evento `RedrawRequested` ejecuta `App::redraw()`.

`redraw()` obtiene el tamaño físico de la ventana y descarta fotogramas con área nula. Calcula `dt` con `Instant::now()` y limita el intervalo a 0.05 s. Esta limitación evita saltos grandes tras interrupciones del proceso. La medición del tiempo es responsabilidad de `std::time`; OpenGL no interviene en la simulación.

`Game::update(dt)` incrementa `time`, que se usa para animaciones puramente visuales. Si la partida está en pausa, retorna sin modificar la física. En estados `Ready` o `Playing` actualiza la pala; en `LifeLost` y `LevelClear` decrementa temporizadores y ejecuta transiciones.

La pala se mueve por dos fuentes. Si hay entrada de teclado (`key_left`/`key_right`), su posición se integra linealmente a velocidad constante y se actualiza `pointer_x` al centro de la pala. Si no hay teclado pero existe posición de puntero, se aplica una aproximación exponencial hacia el objetivo. Finalmente se restringe la posición al campo de juego con `clamp`. Esta lógica es numérica y determinista respecto de la entrada recibida.

La física de la bola solo se ejecuta en `Phase::Playing`. El juego acumula `dt` en `accum`, lo limita a 0.1 s y consume intervalos fijos de `PHYS_DT = 1/480`. El uso de subpasos fijos desacopla la estabilidad de colisiones de la frecuencia de renderizado. Si un subpaso produce un cambio de fase, el bucle de física se interrumpe.

## 7. Paso físico, colisiones y reglas

Cada subpaso (`step`) integra la posición de la bola según su velocidad. Después aplica restricciones geométricas en este orden:

1. **Bordes laterales.** Si la bola sale por la izquierda o por la derecha del campo, se recoloca en el límite y se corrige el signo de `vx`.
2. **Borde superior.** Si cruza el límite superior, se recoloca y se corrige `vy`.
3. **Pala.** La colisión se evalúa solo cuando la bola desciende. Se comprueba solapamiento entre la bola y la pala. Al impactar, la bola se sitúa sobre la pala y su dirección se recalcula según la posición relativa del impacto: el centro produce un rebote casi vertical y los extremos aumentan el ángulo. La magnitud de la velocidad aumenta 3 unidades, con máximo `MAX_SPEED`.
4. **Ladrillos.** `hit_brick()` busca un ladrillo activo con solapamiento. La resolución usa la menor penetración para decidir eje de rebote, corrige la posición y cambia el signo de la velocidad correspondiente. El ladrillo pasa a `alive = false`, se suma su puntuación y se incrementa la velocidad en 2 unidades. `rescale()` renormaliza el vector velocidad para conservar la magnitud objetivo. Se permiten hasta tres resoluciones por subpaso para tratar contactos cercanos a esquinas o huecos.
5. **Fin de nivel.** Si no quedan ladrillos activos, la fase cambia a `LevelClear(1.2)`.
6. **Pérdida de vida.** Si la bola cae por debajo de `CANVAS_H`, se decrementa `lives` con `saturating_sub` y la fase pasa a `LifeLost(0.8)`.

Las colisiones son procedimientos geométricos definidos en el código del juego. OpenGL no participa en la detección ni en la respuesta; solo recibirá más tarde la geometría resultante.

El lanzamiento de la bola introduce aleatoriedad controlada. `launch()` solicita al RNG una dirección y un ángulo. La aleatoriedad afecta la trayectoria inicial, pero no la física posterior. Como el RNG también se usa para generar niveles, su estado constituye una secuencia única de eventos pseudoaleatorios durante la ejecución.

## 8. Progresión, reinicio y transición de niveles

Cuando la fase es `LifeLost`, el temporizador desciende con `dt`. Al expirar, si no quedan vidas la partida pasa a `GameOver`; si quedan, se recoloca la bola y se vuelve a `Ready`. En `LevelClear`, al expirar el temporizador se invoca `next_level()`.

`next_level()` incrementa el nivel, recalcula la velocidad base con un aumento del 8 % por nivel y la limita a 1500. Después genera un nuevo muro procedural con el mismo `Rng` ya avanzado. Esto implica que los niveles dependen del historial de consumo del generador: la misma semilla inicial reproduce la secuencia completa, no solo el primer muro.

`restart()` reinicia puntuación, vidas, nivel, velocidad, acumulador y pausa, pero conserva la instancia de `Rng` y su estado interno. Por ello, un reinicio no reembolsa la secuencia pseudoaleatoria; genera el siguiente muro de esa secuencia. Esta decisión es visible en el código y forma parte del comportamiento reproducible del sistema.

## 9. Renderizado

Después de actualizar la simulación, `redraw()` inicia el renderizado. `Renderer::begin()` limpia el vector de vértices en CPU. A continuación `Game::draw()` emite primitivas en un orden deliberado, porque OpenGL dibuja con mezcla y sin profundidad.

Primero se dibujan halos de glow para ladrillos activos, pala y bola. La función `glow()` genera tres rectángulos translúcidos concéntricos por objeto, con extensiones y alfas distintas según sea un objeto grande o la bola. Cada rectángulo se descompone en dos triángulos dentro de `Renderer::rect()`. El efecto de brillo es una aproximación geométrica; no usa shaders de posproceso, texturas ni framebuffer adicional.

Después se dibujan los cuerpos sólidos: ladrillos, pala y bola. La pala se dibuja como rectángulo verde y luego recibe una muesca central formada por dos triángulos del color de fondo. Esta muesca no modifica la geometría de colisión; solo afecta la representación.

El HUD se construye en `draw_hud()`. La puntuación se formatea con `format!(\"{:05}\")`, se calcula su ancho con la métrica de la fuente bitmap y se coloca alineada a la derecha. Las vidas se dibujan como rectángulos verdes. El texto se genera en `font.rs`: cada carácter se traduce a una matriz 5×7 de bits, y cada bit activo produce un rectángulo de tamaño `scale`. El texto es, por tanto, geometría ordinaria dentro del mismo lote de triángulos.

La superposición de estado se dibuja al final. Según `Phase` y `paused`, se muestran mensajes como `NIVEL`, `PULSA ESPACIO`, `PAUSA`, `NIVEL COMPLETADO` o `FIN DEL JUEGO`. El parpadeo se calcula con `time.sin()`, una función numérica de Rust aplicada sobre el temporizador acumulado.

## 10. Envío a OpenGL y presentación

`Renderer::flush()` transforma el lote acumulado en comandos gráficos. Primero calcula el viewport de letterbox: obtiene una escala uniforme a partir del tamaño de ventana, centra el área útil y guarda ese viewport para conversiones posteriores de cursor. Después establece el viewport de ventana completa, limpia el color de fondo, establece el viewport del lienzo lógico y activa el programa de shaders.

El uniforme `u_canvas` recibe el tamaño lógico del lienzo. El VAO y el VBO se enlazan; si hay vértices, el vector de CPU se convierte en un slice de bytes con `bytemuck::cast_slice()` y se carga con `buffer_data_u8_slice()`. Finalmente, `draw_arrays(glow::TRIANGLES, 0, vertex_count)` dibuja todo el lote en una llamada. Al terminar, se desliga el VAO y se vacía el vector de vértices.

Este diseño separa con claridad las capas: Rust organiza memoria y ownership; `bytemuck` garantiza una vista de bytes válida para `Vertex`; OpenGL recibe un búfer contiguo y ejecuta el pipeline de sombreado. La conversión de coordenadas se realiza en el shader, no en CPU.

Tras el dibujo, si se configuró `--screenshot` y se alcanzó el número de fotogramas solicitado, `save_ppm()` lee el framebuffer con `glReadPixels` al vector RGBA, reordena filas para corregir la orientación vertical y escribe un archivo PPM. La lectura del framebuffer es una operación OpenGL; la construcción del archivo y su escritura son operaciones de Rust sobre memoria y sistema de archivos. Si no hay captura pendiente, se llama a `swap_buffers()` para presentar la imagen.

## 11. Terminación y liberación de recursos

La terminación puede originarse por `Esc`, por cierre de ventana o por completar una captura. En esos casos se invoca `event_loop.exit()`. Al finalizar, `exiting()` asigna `None` a `self.gl`, lo que destruye `GlState`.

La destrucción de `GlState` libera en orden los campos de Rust. Cuando `Renderer` se destruye, su implementación de `Drop` ejecuta `delete_program`, `delete_vertex_array` y `delete_buffer` dentro de un bloque `unsafe`. Este punto cierra el ciclo de vida de los recursos OpenGL creados durante la sesión.

## 12. Contraste funcional entre componentes

La ejecución puede describirse como la interacción de tres capas con responsabilidades distintas:

| Capa | Componentes | Función durante la ejecución |
| --- | --- | --- |
| OpenGL / plataforma gráfica | Contexto, superficie, shaders, VAO, VBO, blend, viewport, `draw_arrays`, `read_pixels`, swap | Provee el mecanismo de rasterización y presentación. Recibe geometría y estado gráfico; no conoce reglas de Breakout. |
| Rust y bibliotecas de soporte | `Option`, `Result`, `Vec`, `Instant`, `SystemTime`, módulos, rasgos, préstamos, `Drop`, `winit`, `glutin`, `glow`, `bytemuck` | Provee estructura, seguridad de memoria, despacho de eventos, tiempo, carga de funciones y delimitación de operaciones inseguras. |
| Componentes de dominio generados a propósito | `Args`, `Rng`, `Brick`, `reference()`, `generate()`, `Phase`, `Game`, `Ball`, fuente bitmap, constantes de juego | Definen el significado del programa: configuración, aleatoriedad reproducible, nivel, reglas, puntuación, estados y representación visual del juego. |

La operación completa depende de esta división. OpenGL ejecuta el dibujo, pero dibuja únicamente lo que el juego le entrega. Rust organiza la propiedad de los datos y el orden de las llamadas, pero no define por sí mismo la mecánica de Breakout. Los componentes de dominio determinan la conducta del juego, pero requieren el bucle de eventos, el tiempo y el pipeline gráfico para convertirse en una ejecución interactiva.