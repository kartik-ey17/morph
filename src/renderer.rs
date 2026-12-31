
use crate::apple::AppleShape;
use crate::canvas::Canvas;

/// Converts a visual density value into a character.
///
/// Higher density means a visually heavier character.
fn character_for_density(density: f32) -> &'static str {
    if density >= 0.82 {
        "@"
    } else if density >= 0.68 {
        "#"
    } else if density >= 0.54 {
        "%"
    } else if density >= 0.40 {
        "*"
    } else if density >= 0.28 {
        "+"
    } else if density >= 0.16 {
        ":"
    } else {
        "."
    }
}

/// Renders an apple into a rectangular region of the canvas.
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

    // Ensure the complete rendering region fits inside the canvas.
    if origin_x > canvas.width()
        || origin_y > canvas.height()
        || width > canvas.width() - origin_x
        || height > canvas.height() - origin_y
    {
        return Err("Apple rendering region extends outside the canvas".to_string());
    }

    for row in 0..height {
        let normalized_y =
            -1.0 + 2.0 * row as f32 / (height - 1) as f32;

        for column in 0..width {
            let normalized_x =
                -1.04 + 2.08 * column as f32 / (width - 1) as f32;

            let sample = apple.sample(normalized_x, normalized_y);

            if !sample.inside {
                continue;
            }

            // The edge should be visually heavier than the interior.
            // The exponential falloff makes the transition gradual.
            let edge_weight = (-sample.boundary * 14.0).exp();

            // Add subtle directional lighting from the upper-left.
            let lighting =
                (-(normalized_x + normalized_y) * 0.5).clamp(-1.0, 1.0);

            let density =
                (0.18 + edge_weight * 0.68 + lighting * 0.07)
                    .clamp(0.0, 1.0);

            let character = character_for_density(density);

            canvas.set(
                origin_x + column,
                origin_y + row,
                character,
            )?;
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
            canvas.get(50, 22),
            Some(Cell::Grapheme { .. })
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

    #[test]
    fn rejects_region_outside_canvas() {
        let mut canvas = Canvas::new(100, 45);
        let apple = AppleShape::new();

        assert!(
            render_apple(&mut canvas, &apple, 80, 10, 50, 20).is_err()
        );
    }

    #[test]
    fn denser_regions_use_heavier_characters() {
        assert_eq!(character_for_density(0.95), "@");
        assert_eq!(character_for_density(0.72), "#");
        assert_eq!(character_for_density(0.10), ".");
    }
}
