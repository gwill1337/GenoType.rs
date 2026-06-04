use glam::Vec2;
use softbuffer::{Context, Surface};
use winit::keyboard::ModifiersState;
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent, MouseScrollDelta},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;

struct FractallApp {
    window: Option<Rc<Window>>,
    context: Option<Context<Rc<Window>>>,
    surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    start_time: Instant,
    is_dna: bool,
    zoom: f32,
    modifiers: ModifiersState,
}

impl ApplicationHandler for FractallApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            // Выбираем заголовок окна в зависимости от режима
            let title = if self.is_dna { "DNA Spiral" } else { "Tree" };

            let attr = Window::default_attributes()
                .with_title(title)
                .with_transparent(true)
                .with_decorations(false)
                .with_inner_size(winit::dpi::LogicalSize::new(WIDTH, HEIGHT));

            let window = Rc::new(event_loop.create_window(attr).unwrap());
            let context = Context::new(window.clone()).unwrap();
            let surface = Surface::new(&context, window.clone()).unwrap();

            self.window = Some(window);
            self.context = Some(context);
            self.surface = Some(surface);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(window) = &self.window else {return};
        let Some(surface) = &mut self.surface else {return};

        match event {
            WindowEvent::KeyboardInput { event: key_ev, ..} => {
                if key_ev.logical_key == Key::Named(NamedKey::Escape) {
                    event_loop.exit();
                }
            }

            WindowEvent::MouseInput { state: ElementState::Pressed, .. } => {
                let _ = window.drag_window();
            }

            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
            }

            WindowEvent::MouseWheel { delta, .. } => {
                if self.modifiers.control_key() {
                    let scroll_amount = match delta {
                        MouseScrollDelta::LineDelta(_, y) => y,
                        MouseScrollDelta::PixelDelta(pos) => pos.y as f32 * 0.1,
                    };

                    // Изменяем зум экспоненциально для плавности
                    if scroll_amount > 0.0 {
                        self.zoom *= 1.1;
                    } else if scroll_amount < 0.0 {
                        self.zoom /= 1.1;
                    }

                    // Ограничиваем зум, чтобы не улететь в бесконечность
                    self.zoom = self.zoom.clamp(0.2, 20.0);
                }
            }

            WindowEvent::RedrawRequested => {
                let size = window.inner_size();
                if size.width == 0 || size.height == 0 { return; }

                surface.resize(
                    NonZeroU32::new(size.width).unwrap(),
                    NonZeroU32::new(size.height).unwrap(),
                ).unwrap();

                let mut buffer = surface.buffer_mut().unwrap();
                let mut pixmap = tiny_skia::Pixmap::new(size.width, size.height).unwrap();
                
                let time = self.start_time.elapsed().as_secs_f32();
                
                // Проверяем флаг и вызываем нужный генератор графики
                
                if self.is_dna {
                    let center_x = size.width as f32 / 2.0;
                    let start_y = size.height as f32 - 50.0;
                    let transform = tiny_skia::Transform::from_translate(-center_x, -start_y)
                        .post_scale(self.zoom, self.zoom)
                        .post_translate(center_x, start_y);
                    draw_dna(&mut pixmap, center_x, start_y, 120, time, transform);
                } else {
                    let start_pos = glam::vec2(size.width as f32 / 2.0, size.height as f32);
                    let transform = tiny_skia::Transform::from_translate(-start_pos.x, -start_pos.y)
                        .post_scale(self.zoom, self.zoom)
                        .post_translate(start_pos.x, start_pos.y);

                    draw_tree(&mut pixmap, start_pos, -std::f32::consts::FRAC_PI_2, 140.0, 11, time, transform);
                }

                // Конвертируем пиксели из Skia в формат окна (ARGB)
                for (buf_pixel, skia_pixel) in buffer.iter_mut().zip(pixmap.pixels()) {
                    let a = skia_pixel.alpha() as u32;
                    let r = skia_pixel.red() as u32;
                    let g = skia_pixel.green() as u32;
                    let b = skia_pixel.blue() as u32;
                    *buf_pixel = (a << 24) | (r << 16) | (g << 8) | b;
                }

                buffer.present().unwrap();

                std::thread::sleep(Duration::from_millis(16));
                window.request_redraw();
            }
            _ => {}
        }
    }
}

fn draw_tree(
    canvas: &mut tiny_skia::Pixmap,
    pos: Vec2,
    angle: f32,
    length: f32,
    depth: i32,
    time: f32,
    transform: tiny_skia::Transform,
) {
    if depth == 0 {return;}

    let step = (12 - depth) as f32;
    let growth_speed = 0.5; 
    let progress = time * growth_speed;

    if progress < step { return; }

    let current_length = if progress < step + 1.0 {
        length * (progress - step)
    } else {
        length
    };

    let end = pos + Vec2::new(angle.cos(), angle.sin()) * current_length;

    let mut pb = tiny_skia::PathBuilder::new();
    pb.move_to(pos.x, pos.y);
    pb.line_to(end.x, end.y);
    let path = pb.finish().unwrap();

    let mut paint = tiny_skia::Paint::default();
    paint.set_color_rgba8(45, 38, 34, 255);
    paint.anti_alias = true;

    let mut stroke = tiny_skia::Stroke::default();
    stroke.width = (depth as f32 * 0.5).max(0.5);
    stroke.line_cap = tiny_skia::LineCap::Round;

    canvas.stroke_path(&path, &paint, &stroke, transform, None);

    let spread = 0.45;
    draw_tree(canvas, end, angle - spread, length * 0.72, depth - 1, time, transform);
    draw_tree(canvas, end, angle + spread, length * 0.72, depth - 1, time, transform);
}

fn draw_dna(
    canvas: &mut tiny_skia::Pixmap,
    cx: f32,
    start_y: f32,
    steps: i32,
    time: f32,
    transform: tiny_skia::Transform,
) {
    let mut paint = tiny_skia::Paint::default();
    paint.anti_alias = true;

    let mut stroke = tiny_skia::Stroke::default();
    stroke.width = 3.0;
    stroke.line_cap = tiny_skia::LineCap::Round;
    
    for i in 0..steps {
        // Анимация постепенного появления снизу вверх
        if time * 15.0 < i as f32 { break; } 
        
        let y = start_y - (i as f32 * 4.5); 
        let angle = (i as f32 * 0.15) + (time * 2.0); 
        let radius = 50.0; 
        
        let x1 = cx + angle.sin() * radius;
        let x2 = cx - angle.sin() * radius;
        
        // 3D эффект за счет изменения прозрачности по косинусу угла
        let z_depth = angle.cos();
        let alpha = ((z_depth + 1.2) / 2.2 * 255.0) as u8;

        // Отрисовка левой и правой нитей через Rect (замена отсутствующего fill_circle)
        paint.set_color_rgba8(30, 144, 255, alpha);
        if let Some(rect) = tiny_skia::Rect::from_xywh(x1 - 1.5, y - 1.5, 3.0, 3.0) {
            canvas.fill_rect(rect, &paint, transform, None);
        }
        if let Some(rect) = tiny_skia::Rect::from_xywh(x2 - 1.5, y - 1.5, 3.0, 3.0) {
            canvas.fill_rect(rect, &paint, transform, None);
        }

        // Каждые 4 шага рисуем соединяющий мостик
        if i % 4 == 0 {
            let mut pb = tiny_skia::PathBuilder::new();
            pb.move_to(x1, y);
            pb.line_to(x2, y);
            let path = pb.finish().unwrap();

            paint.set_color_rgba8(220, 20, 60, alpha.min(180));
            canvas.stroke_path(&path, &paint, &stroke, transform, None);
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Получаем путь запускаемого файла, берем имя и переводим в нижний регистр
    let exe_path = std::env::current_exe()?;
    let exe_name = exe_path.file_name().unwrap().to_string_lossy().to_lowercase();
    
    // Если имя содержит "dna", включаем режим ДНК, иначе — дерево ("seed")
    let is_dna = exe_name.contains("dna");

    let event_loop = EventLoop::new()?;
    let mut app = FractallApp {
        window: None,
        context: None,
        surface: None,
        start_time: Instant::now(),
        is_dna,
        zoom: 1.0,
        modifiers: ModifiersState::default(),
    };
    event_loop.run_app(&mut app)?;
    Ok(())
}