use std::{
    cell::{Cell as TimeCell, RefCell},
    rc::Rc,
};

use ascii_doom_rs::{
    game::{Action, Controls, Game},
    raycaster::{Cell, FrameBuffer, Rgb},
};
use ratzilla::{
    ratatui::{
        layout::Margin,
        style::{Color, Style},
        text::{Line, Span},
        widgets::Paragraph,
        Terminal,
    },
    CanvasBackend, WebRenderer,
};
use wasm_bindgen::{closure::Closure, JsCast};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    console_error_panic_hook::set_once();
    let game = Rc::new(RefCell::new(Game::new()));
    let controls = Rc::new(RefCell::new(Controls::default()));
    attach_control_listeners(Rc::clone(&controls), Rc::clone(&game));
    let last_frame = Rc::new(TimeCell::new(0.0));
    let backend = CanvasBackend::new()?;
    let terminal = Terminal::new(backend)?;
    terminal.draw_web(move |frame| {
        let area = frame.area().inner(Margin::new(0, 0));
        let now = web_sys::window()
            .and_then(|window| window.performance())
            .map(|clock| clock.now())
            .unwrap_or(16.667);
        let previous = last_frame.replace(now);
        let dt = if previous <= 0.0 {
            1.0 / 60.0
        } else {
            ((now - previous) / 1000.0).clamp(0.0, 0.05)
        };
        let mut game = game.borrow_mut();
        game.apply_controls(*controls.borrow(), dt);
        game.tick(dt);
        let buffer = game.render(area.width as usize, area.height as usize);
        frame.render_widget(Paragraph::new(to_lines(&buffer)), area);
    });
    Ok(())
}

fn attach_control_listeners(controls: Rc<RefCell<Controls>>, game: Rc<RefCell<Game>>) {
    let window = web_sys::window().expect("browser window is available");
    let keydown_controls = Rc::clone(&controls);
    let keydown_game = Rc::clone(&game);
    let keydown =
        Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |event: web_sys::KeyboardEvent| {
            let code = event.code();
            update_control(&mut keydown_controls.borrow_mut(), code.as_str(), true);
            if !event.repeat() {
                let action = match code.as_str() {
                    "Space" => Some(Action::Fire),
                    "KeyE" => Some(Action::Interact),
                    "KeyR" => Some(Action::Restart),
                    "Enter" => Some(Action::Start),
                    _ => None,
                };
                if let Some(action) = action {
                    keydown_game.borrow_mut().input(action);
                }
            }
            if matches!(
                code.as_str(),
                "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" | "Space"
            ) {
                event.prevent_default();
            }
        });
    window
        .add_event_listener_with_callback("keydown", keydown.as_ref().unchecked_ref())
        .expect("keydown listener attaches");
    keydown.forget();

    let keyup_controls = Rc::clone(&controls);
    let keyup =
        Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |event: web_sys::KeyboardEvent| {
            update_control(
                &mut keyup_controls.borrow_mut(),
                event.code().as_str(),
                false,
            );
        });
    window
        .add_event_listener_with_callback("keyup", keyup.as_ref().unchecked_ref())
        .expect("keyup listener attaches");
    keyup.forget();

    let blur = Closure::<dyn FnMut(web_sys::Event)>::new(move |_event: web_sys::Event| {
        *controls.borrow_mut() = Controls::default();
    });
    window
        .add_event_listener_with_callback("blur", blur.as_ref().unchecked_ref())
        .expect("blur listener attaches");
    blur.forget();
}

fn update_control(controls: &mut Controls, code: &str, pressed: bool) {
    match code {
        "KeyW" | "ArrowUp" => controls.forward = pressed,
        "KeyS" | "ArrowDown" => controls.back = pressed,
        "KeyA" => controls.left = pressed,
        "KeyD" => controls.right = pressed,
        "ArrowLeft" => controls.turn_left = pressed,
        "ArrowRight" => controls.turn_right = pressed,
        _ => {}
    }
}

fn to_lines(buffer: &FrameBuffer) -> Vec<Line<'static>> {
    (0..buffer.height)
        .map(|y| {
            let mut spans = Vec::new();
            let mut current_fg: Option<Rgb> = None;
            let mut current_bg: Option<Rgb> = None;
            let mut run = String::new();
            for x in 0..buffer.width {
                let Cell { ch, fg, bg } = buffer.get(x, y);
                if current_fg.is_some_and(|color| color != fg)
                    || current_bg.is_some_and(|color| color != bg)
                {
                    spans.push(Span::styled(
                        std::mem::take(&mut run),
                        Style::default()
                            .fg(to_color(current_fg.unwrap_or_default()))
                            .bg(to_color(current_bg.unwrap_or_default())),
                    ));
                }
                current_fg = Some(fg);
                current_bg = Some(bg);
                run.push(ch);
            }
            if !run.is_empty() {
                spans.push(Span::styled(
                    run,
                    Style::default()
                        .fg(to_color(current_fg.unwrap_or_default()))
                        .bg(to_color(current_bg.unwrap_or_default())),
                ));
            }
            Line::from(spans)
        })
        .collect()
}

fn to_color(Rgb(r, g, b): Rgb) -> Color {
    Color::Rgb(r, g, b)
}
