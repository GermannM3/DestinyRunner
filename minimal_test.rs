use winit::{
    event_loop::EventLoop,
    window::WindowBuilder,
};

fn main() {
    println!("🚀 Запуск минимального теста...");

    let event_loop = EventLoop::new().unwrap();
    let window = WindowBuilder::new()
        .with_title("Minimal Test")
        .build(&event_loop)
        .unwrap();

    println!("✅ Окно создано: {}x{}", window.inner_size().width, window.inner_size().height);

    // Создаем простую сцену на основе JSON структуры
    use kengaai_scene_fps::*;
    let scene = FpsScene {
        meta: Meta {
            schema: "TestScene".to_string(),
            version: "0.1.0".to_string(),
            name: "Minimal Test".to_string(),
        },
        render: Render {
            clear_color: [0.0, 0.0, 0.0, 1.0],
        },
        player: Player {
            spawn: [0.0, 2.0, 5.0],
            yaw: 0.0,
            pitch: 0.0,
            r#move: Move {
                speed: 4.0,
                run: 8.0,
            },
        },
        level: Level {
            boxes: vec![],
            meshes: vec![],
        },
        lights: vec![],
        weapons: vec![],
        particles: vec![],
        enemies: vec![],
        triggers: vec![],
        goals: Some(Goals {
            r#type: "none".to_string(),
            point: [0.0, 0.0, 0.0],
        }),
        sounds: vec![],
    };

    // Создаем рендерер
    let mut renderer = match kengaai_fps::FpsRenderer::new(&window, &scene) {
        Ok(r) => {
            println!("✅ Рендерер создан!");
            r
        },
        Err(e) => {
            println!("❌ Ошибка создания рендерера: {:?}", e);
            return;
        }
    };

    // Рендерим один кадр
    println!("🎨 Рендерим кадр...");
    match renderer.render_test_cube() {
        Ok(()) => {
            println!("✅ Кадр отрендерен!");
        },
        Err(e) => {
            println!("❌ Ошибка рендеринга: {:?}", e);
        }
    }

    println!("🎉 Тест завершен!");
}
