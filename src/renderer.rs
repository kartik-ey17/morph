
use crate::apple::AppleShape;
use crate::canvas::Canvas;
pub fn render_apple(
    canvas: &mut Canvas,
    apple: &AppleShape,
    origin_x: usize,
    origin_y: usize,
    width: usize,
    height: usize,
) -> Result<(), String> {
    if width < 2 || height < 2 {
        return Err("Apple rendering region must be at least 2x2".to_string());
    }
    for row in 0..height {
        let normalized_y =
            -1.0 + 2.0 * row as f32 / (height - 1) as f32;

        for column in 0..width {
            let normalized_x =
                -1.04 + 2.08 * column as f32 / (width - 1) as f32;

            let sample = apple.sample(normalized_x, normalized_y);

            if sample.inside {
                canvas.set(
                    origin_x + column,
                    origin_y + row,
                    "#",
                )?;
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Cell;

    #[test]
    fn renders_apple_center() {
        let mut canvas = Canvas::new(100, 45);
        let apple = AppleShape::new();

        render_apple(&mut canvas, &apple, 25, 8, 50, 28).unwrap();

        assert!(matches!(
            canvas.get(50, 21),
            Some(Cell::Grapheme { text, .. }) if text == "#"
        ));
    }

    #[test]
    fn leaves_background_untouched() {
        let mut canvas = Canvas::new(100, 45);
        let apple = AppleShape::new();

        render_apple(&mut canvas, &apple, 25, 8, 50, 28).unwrap();

        assert_eq!(canvas.get(0, 0), Some(&Cell::Empty));
    }

    #[test]
    fn rejects_too_small_region() {
        let mut canvas = Canvas::new(100, 45);
        let apple = AppleShape::new();

        assert!(
            render_apple(&mut canvas, &apple, 10, 10, 1, 20).is_err()
        );
    }
}
