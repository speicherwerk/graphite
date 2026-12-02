mod edit_state;
mod graph;

use macroquad::prelude::*;

use edit_state::*;
use graph::*;

#[macroquad::main("Graphite")]
async fn main() {
    println!("Copyright (c) 2026 speicherwerk.");
    println!("This program comes with ABSOLUTELY NO WARRANTY.");
    println!(
        "This is free software, and you are welcome to redisctribute it under certain conditions."
    );
    let mut graph = Graph::new();
    let mut edit = EditState::None(0);
    // cursor on mouse down to distinguish between drag and click
    let mut cursor0: Option<(f32, f32)> = None;
    let mut mouse_dragging = false;

    loop {
        clear_background(WHITE);
        if is_mouse_button_down(MouseButton::Left) {
            if let Some(c) = cursor0 {
                if c != mouse_position() {
                    mouse_dragging = true;
                }
            } else {
                cursor0 = Some(mouse_position());
            }
        } else if cursor0.is_some() {
            if mouse_dragging {
                mouse_dragging = false;
                edit = edit.left_mouse_drag_stop();
            } else {
                edit = edit.left_mouse_clicked(mouse_position(), &mut graph);
            }
            cursor0 = None;
        }
        if mouse_dragging {
            edit = edit.left_mouse_dragging(mouse_position(), &mut graph);
        }
        graph.render(edit.selected());
        next_frame().await;
    }
}
