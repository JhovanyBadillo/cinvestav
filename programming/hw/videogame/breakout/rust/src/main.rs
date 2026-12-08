mod consts;
mod font;
mod game;
mod levels;
mod renderer;

use crate::game::Game;
use crate::renderer::Renderer;
use glutin::config::{Config, ConfigTemplateBuilder};
use glutin::context::{ContextApi, ContextAttributesBuilder, PossiblyCurrentContext, Version};
use glutin::display::GetGlDisplay;
use glutin::prelude::*;
use glutin::surface::{Surface, SwapInterval, WindowSurface};
use glutin_winit::{DisplayBuilder, GlWindow};
use raw_window_handle::HasWindowHandle;
use std::num::NonZeroU32;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

struct Args {
    seed: u64,
    reference: bool,
    screenshot: Option<String>,
    screenshot_frames: u32,
    window_size: (u32, u32),
}

impl Args {
    fn parse() -> Self {
        let default_seed: u64 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);

        let mut args = Self {
            seed: default_seed,
            reference: false,
            screenshot: None,
            screenshot_frames: 4,
            window_size: (1280, 1018),
        };

        let mut iter = std::env::args().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--seed" => {
                    if let Some(v) = iter.next() {
                        args.seed = v.parse().unwrap_or(args.seed);
                    }
                }
                "--reference" => args.reference = true,
                "--screenshot" => {
                    args.screenshot = iter.next();
                }
                "--size" => {
                    if let Some(v) = iter.next() {
                        if let Some((w, h)) = v.split_once('x') {
                            if let (Ok(w), Ok(h)) = (w.parse(), h.parse()) {
                                if w >= 320 && h >= 240 {
                                    args.window_size = (w, h);
                                }
                            }
                        }
                    }
                }
                "--frames" => {
                    if let Some(v) = iter.next() {
                        args.screenshot_frames = v.parse().unwrap_or(args.screenshot_frames).max(1);
                    }
                }
                other => eprintln!("Argumento ignorado: {other}"),
            }
        }
        args
    }
}

struct GlState {
    renderer: Renderer,
    surface: Surface<WindowSurface>,
    context: PossiblyCurrentContext,
    _config: Config,
    window: Window,
}

struct App {
    gl: Option<GlState>,
    game: Game,
    args: Args,
    cursor_visible: bool,
    last_frame: Instant,
    frame_count: u32,
}

impl App {
    fn new(args: Args) -> Self {
        let game = Game::new(args.seed, args.reference);
        Self {
            gl: None,
            game,
            args,
            cursor_visible: true,
            last_frame: Instant::now(),
            frame_count: 0,
        }
    }

    fn init_gl(
        &mut self,
        event_loop: &ActiveEventLoop,
    ) -> Result<GlState, Box<dyn std::error::Error>> {
        let attrs = Window::default_attributes()
            .with_title("Breakout")
            .with_inner_size(LogicalSize::new(
                self.args.window_size.0 as f64,
                self.args.window_size.1 as f64,
            ))
            .with_min_inner_size(LogicalSize::new(640.0, 509.0))
            .with_resizable(true)
            .with_transparent(false);

        let template = ConfigTemplateBuilder::new().with_alpha_size(0);
        let display_builder = DisplayBuilder::new().with_window_attributes(Some(attrs));
        let (window, gl_config) = display_builder.build(event_loop, template, pick_config)?;
        let window = window.expect("no se pudo crear la ventana");

        let raw_window_handle = window.window_handle().ok().map(|h| h.as_raw());
        let context_attributes = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::OpenGl(Some(Version::new(3, 3))))
            .build(raw_window_handle);

        let not_current = unsafe {
            gl_config
                .display()
                .create_context(&gl_config, &context_attributes)
                .expect("no se pudo crear el contexto OpenGL 3.3")
        };

        let surface_attributes = window.build_surface_attributes(Default::default())?;
        let surface = unsafe {
            gl_config
                .display()
                .create_window_surface(&gl_config, &surface_attributes)?
        };

        let context = not_current.make_current(&surface)?;
        let _ = surface.set_swap_interval(
            &context,
            SwapInterval::Wait(NonZeroU32::new(1).expect("vsync")),
        );

        let renderer = Renderer::new(&gl_config.display());

        Ok(GlState {
            renderer,
            surface,
            context,
            _config: gl_config,
            window,
        })
    }

    fn update_cursor_visibility(&mut self) {
        let visible = self.game.should_show_cursor();
        if self.cursor_visible == visible {
            return;
        }
        if let Some(gl) = &self.gl {
            gl.window.set_cursor_visible(visible);
        }
        self.cursor_visible = visible;
    }

    fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        let Some(gl) = self.gl.as_mut() else {
            return;
        };

        let size = gl.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }

        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().min(0.05);
        self.last_frame = now;

        self.game.update(dt);

        gl.renderer.begin();
        self.game.draw(&mut gl.renderer);
        gl.renderer.flush(size.width, size.height);

        if let Some(path) = &self.args.screenshot {
            self.frame_count += 1;
            if self.frame_count >= self.args.screenshot_frames {
                if let Err(err) = gl.renderer.save_ppm(size.width, size.height, path) {
                    eprintln!("No se pudo guardar la captura: {err}");
                }
                event_loop.exit();
                return;
            }
        }

        let _ = gl.surface.swap_buffers(&gl.context);
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gl.is_some() {
            return;
        }
        match self.init_gl(event_loop) {
            Ok(gl) => {
                self.gl = Some(gl);
                self.last_frame = Instant::now();
                self.update_cursor_visibility();
            }
            Err(err) => {
                eprintln!("Error inicializando OpenGL: {err}");
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
                return;
            }
            WindowEvent::Resized(size) => {
                if size.width > 0 && size.height > 0 {
                    if let Some(gl) = &mut self.gl {
                        gl.window.resize_surface(&gl.surface, &gl.context);
                    }
                }
            }
            WindowEvent::RedrawRequested => self.redraw(event_loop),
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(gl) = &self.gl {
                    let (cx, _cy) = gl.renderer.screen_to_canvas(position.x, position.y);
                    self.game.set_pointer(cx, 0.0);
                }
            }
            WindowEvent::MouseInput { state, button, .. }
                if state == ElementState::Pressed && button == MouseButton::Left =>
            {
                self.game.on_primary();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
                if let PhysicalKey::Code(code) = event.physical_key {
                    match code {
                        KeyCode::ArrowLeft | KeyCode::KeyA => self.game.set_left(pressed),
                        KeyCode::ArrowRight | KeyCode::KeyD => self.game.set_right(pressed),
                        KeyCode::Space if pressed && !event.repeat => self.game.on_space(),
                        KeyCode::KeyP if pressed && !event.repeat => self.game.toggle_pause(),
                        KeyCode::KeyR if pressed && !event.repeat => self.game.restart(),
                        KeyCode::Escape if pressed && !event.repeat => event_loop.exit(),
                        _ => {}
                    }
                }
            }
            WindowEvent::Focused(false) => self.game.pause_on_focus_loss(),
            _ => {}
        }

        self.update_cursor_visibility();
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(gl) = &self.gl {
            gl.window.request_redraw();
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.gl = None;
    }
}

fn pick_config(configs: Box<dyn Iterator<Item = Config> + '_>) -> Config {
    configs
        .reduce(|acc, config| {
            if config.num_samples() < acc.num_samples() {
                config
            } else {
                acc
            }
        })
        .expect("no hay configuración OpenGL compatible")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Args = Args::parse();
    let event_loop: EventLoop<()> = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app: App = App::new(args);
    event_loop.run_app(&mut app)?;
    Ok(())
}
