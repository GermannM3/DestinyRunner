use std::time::Instant;
use winit::{
    event::*,
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};

fn main() {
    env_logger::init();

    let event_loop = EventLoop::new().unwrap();
    let window = WindowBuilder::new()
        .with_title("Simple Render Test")
        .build(&event_loop)
        .unwrap();

    // Создаем простой рендерер
    let renderer = match kengaai_fps::FpsRenderer::new(&window, &Default::default()) {
        Ok(r) => {
            println!("✅ Рендерер создан!");
            r
        },
        Err(e) => {
            println!("❌ Ошибка создания рендерера: {:?}", e);
            return;
        }
    };

    let mut last_time = Instant::now();
    let win_id = window.id();

    event_loop.run(move |event, target| {
        match event {
            Event::WindowEvent { event, window_id } if window_id == win_id => {
                match event {
                    WindowEvent::CloseRequested => {
                        println!("👋 Выход");
                        target.exit();
                    },
                    WindowEvent::KeyboardInput { event, .. } => {
                        if event.logical_key == winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape) {
                            target.exit();
                        }
                    },
                    _ => {}
                }
            }
            Event::AboutToWait => {
                target.set_control_flow(ControlFlow::Poll);
                window.request_redraw();
            }
            Event::WindowEvent { event: WindowEvent::RedrawRequested, window_id } if window_id == win_id => {
                let now = Instant::now();
                let dt = (now - last_time).as_secs_f32();
                last_time = now;

                println!("🔄 Кадр рендеринга, dt={:.4}ms", dt * 1000.0);

                // Рендерим простой куб
                println!("🎨 Рендеринг куба...");
                match renderer.render_test_cube() {
                    Ok(()) => {
                        println!("✅ Куб отрендерен!");
                    },
                    Err(e) => {
                        println!("❌ Ошибка рендеринга куба: {:?}", e);
                    }
                }

                window.request_redraw();
            }
            _ => {}
        }
    }).unwrap();
}
