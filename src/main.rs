// ——————————————— Core Genome ———————————————
// ——————————————— Organells/Crates/Imports ———————————————
use {glam::Vec2, softbuffer::{Context, Surface}, std::{num::NonZeroU32, rc::Rc, time::{Duration, Instant}}, winit::{keyboard::{ModifiersState, Key, NamedKey}, application::ApplicationHandler, event::{ElementState, WindowEvent, MouseScrollDelta}, event_loop::{ActiveEventLoop, EventLoop}, window::{Window, WindowId}}};
// ——————————————— Codons/Constants ———————————————
const W: u32 = 1920; const H: u32 = 1080;
// ——————————————— Phenotype / State ———————————————
struct FractallApp {w: Option<Rc<Window>>, c: Option<Context<Rc<Window>>>, s: Option<Surface<Rc<Window>, Rc<Window>>>, st: Instant, dna: bool, z: f32, md: ModifiersState}
// ——————————————— StructuralGenes ———————————————
impl ApplicationHandler for FractallApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) { if self.w.is_none() {
            let attr = Window::default_attributes().with_title( if self.dna { "DNA Spiral" } else { "Tree" } ).with_transparent(true).with_decorations(false).with_inner_size(winit::dpi::LogicalSize::new(W, H));
            let w = Rc::new(event_loop.create_window(attr).unwrap()); let c = Context::new(w.clone()).unwrap(); let s = Surface::new(&c, w.clone()).unwrap();
            self.w = Some(w); self.c = Some(c); self.s = Some(s);
        }
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, ev: WindowEvent) {
        let (Some(w), Some(s)) = (&self.w, &mut self.s) else {return};
        match ev {
            WindowEvent::KeyboardInput { event: key_ev, ..} => if key_ev.logical_key == Key::Named(NamedKey::Escape) { event_loop.exit(); },
            WindowEvent::MouseInput { state: ElementState::Pressed, .. } => { let _ = w.drag_window(); },
            WindowEvent::ModifiersChanged(modifiers) => { self.md = modifiers.state(); },
            WindowEvent::MouseWheel { delta, .. } => {
                if self.md.control_key() {
                    let scroll = match delta { MouseScrollDelta::LineDelta(_, y) => y, MouseScrollDelta::PixelDelta(pos) => pos.y as f32 * 0.1, };
                    self.z = (self.z * if scroll > 0.0 { 1.1 } else { 1.0 / 1.1 }).clamp(0.2, 20.0);
                }
            },
            WindowEvent::RedrawRequested => {
                let size = w.inner_size();
                if size.width == 0 || size.height == 0 { return; }
                s.resize(NonZeroU32::new(size.width).unwrap(), NonZeroU32::new(size.height).unwrap()).unwrap();
                let (mut buf, mut pim) = (s.buffer_mut().unwrap(), tiny_skia::Pixmap::new(size.width, size.height).unwrap());
                let t = self.st.elapsed().as_secs_f32();
                let (cx, sy) = (size.width as f32 / 2.0, size.height as f32);
                let tf = tiny_skia::Transform::from_translate(-cx, -sy).post_scale(self.z, self.z).post_translate(cx, sy);
                if self.dna {draw_dna(&mut pim, cx, sy - 50.0, 120, t, tf);}
                else { draw_tree(&mut pim, glam::vec2(cx, sy), -std::f32::consts::FRAC_PI_2, 140.0, 11, t, tf); }
                buf.iter_mut().zip(pim.pixels()).for_each(|(b, p)| *b = u32::from_be_bytes([p.alpha(), p.red(), p.green(), p.blue()]));
                buf.present().unwrap(); std::thread::sleep(Duration::from_millis(16)); w.request_redraw();
            },
            _ => {}
        }
    }
}
fn draw_tree( can: &mut tiny_skia::Pixmap, pos: Vec2, a: f32, l: f32, d: i32, t: f32, tf: tiny_skia::Transform, ) {
    if d == 0 || t * 0.5 < (12 - d) as f32 { return; }
    let cl = if t * 0.5 < (13-d) as f32 { l * (t * 0.5 - (12 -d) as f32) } else { l };
    let end = pos + Vec2::new(a.cos(), a.sin()) * cl;
    let mut pb = tiny_skia::PathBuilder::new(); pb.move_to(pos.x, pos.y); pb.line_to(end.x, end.y);
    let mut pnt = tiny_skia::Paint::default(); pnt.set_color_rgba8(45, 38, 34, 255); pnt.anti_alias = true;
    can.stroke_path(&pb.finish().unwrap(), &pnt, &tiny_skia::Stroke {width: (d as f32 * 0.5).max(0.5), line_cap: tiny_skia::LineCap::Round, ..Default::default() }, tf, None);
    draw_tree(can, end, a - 0.45, l * 0.72, d - 1, t, tf); draw_tree(can, end, a + 0.45, l * 0.72, d - 1, t, tf);
}
fn draw_dna( can: &mut tiny_skia::Pixmap, cx: f32, sy: f32, stp: i32, t: f32, tf: tiny_skia::Transform, ) {
    let mut pnt = tiny_skia::Paint::default(); pnt.anti_alias = true;
    for i in 0..stp {
        if t * 15.0 < i as f32 { break; } 
        let (y, a) = (sy - (i as f32 * 4.5), (i as f32 * 0.15) + (t * 2.0));
        let (x1, x2, alpha) = (cx + a.sin() * 50.0, cx - a.sin() * 50.0, ((a.cos() + 1.2) / 2.2 * 255.0) as u8);
        pnt.set_color_rgba8(30, 144, 255, alpha);
        if let Some(r) = tiny_skia::Rect::from_xywh(x1 - 1.5, y - 1.5, 3.0, 3.0) { can.fill_rect(r, &pnt, tf, None); }
        if let Some(r) = tiny_skia::Rect::from_xywh(x2 - 1.5, y - 1.5, 3.0, 3.0) { can.fill_rect(r, &pnt, tf, None); }
        if i % 4 == 0 {
            let mut pb = tiny_skia::PathBuilder::new(); pb.move_to(x1, y); pb.line_to(x2, y); pnt.set_color_rgba8(220, 20, 60, alpha.min(180));
            can.stroke_path(&pb.finish().unwrap(), &pnt, &tiny_skia::Stroke { width: 3.0, line_cap: tiny_skia::LineCap::Round, ..Default::default() }, tf, None);
        }
    }
}
// ——————————————— HoxGenes ———————————————
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let exe_path = std::env::current_exe()?; let exe_name = exe_path.file_name().unwrap().to_string_lossy().to_lowercase(); let dna = exe_name.contains("dna");
    let mut app = FractallApp { w: None, c: None, s: None, st: Instant::now(), dna, z: 1.0, md: ModifiersState::default() };
    EventLoop::new()?.run_app(&mut app)?; Ok(())
}