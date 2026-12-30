
#[path = "../apple.rs"]
mod apple;

#[path = "../canvas.rs"]
mod canvas;

#[path = "../renderer.rs"]
mod renderer;

use apple::AppleShape;
use canvas::{Canvas, Cell};

fn main() {
    let mut canvas = Canvas::new(100, 45);
    let apple = AppleShape::new();

    renderer::render_apple(
        &mut canvas,
        &apple,
        25,  // Left position
        8,   // Top position
        50,  // Width
        28,  // Height
    )
    .expect("Failed to render apple");

    // Print the logical canvas as text.
    for y in 0..45 {
        for x in 0..100 {
            match canvas.get(x, y) {
                Some(Cell::Grapheme { text, .. }) => print!("{text}"),
                Some(Cell::Continuation) | Some(Cell::Empty) | None => print!(" "),
            }
        }
        println!();
    }
}
