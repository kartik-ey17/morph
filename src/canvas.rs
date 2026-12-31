use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Grapheme {
        text: String,
        width: usize,
    },
    Continuation,
}

#[derive(Debug)]
pub struct Canvas {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
}

impl Canvas {
    pub fn new(width: usize , height: usize) -> Self {
        let total_cells = width
            .checked_mul(height)
            .expect("Canvas dimensions are too large");

        Self {
            width,
            height,
            cells: vec![Cell::Empty; total_cells],
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    fn index(&self , x: usize , y: usize) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some (y * self.width + x)
    }

    fn clear_occupant_at(&mut self , x: usize , y: usize) {
        let Some(index) = self.index(x,y) else {
            return;
        };
        match &self.cells[index] {
            Cell::Empty => {}
            Cell::Grapheme { width, .. } => {
                let occupied_width = *width;
                self.cells[index] = Cell::Empty;
                if occupied_width == 2 && x + 1 < self.width {
                    let next_index = y * self.width + x + 1;
                    self.cells[next_index] = Cell::Empty;
                }
            }
            Cell::Continuation => {
                self.cells[index] = Cell::Empty;

                if x > 0 {
                    let previous_index = y * self.width + x - 1;
                    self.cells[previous_index] = Cell::Empty;
                }
            }
        }
    }

    pub fn set(
        &mut self,
        x: usize,
        y: usize,
        grapheme: &str,
    ) -> Result <() , String> {
        let mut graphemes = grapheme.graphemes(true);

        let Some(single_grapheme) = graphemes.next() else {
            return Err("Cannot place an empty grapheme".to_string());
        };

        if graphemes.next().is_some() {
            return Err("Expected exactly one grapheme cluster".to_string());
        }

        let cell_width = UnicodeWidthStr::width(single_grapheme);

        if !(1..=2).contains(&cell_width) {
            return Err(format!(
                "unsupported grapheme width: {cell_width}"
            ));
        }

        if x >= self.width || y >= self.height || cell_width > self.width - x {
            return Err("Grapheme would extend outside the canvas".to_string());
        }
        for offset in 0..cell_width {
            self.clear_occupant_at(x + offset , y);
        }

        let index = y * self.width + x;

        self.cells[index] = Cell::Grapheme {
            text: single_grapheme.to_string(),
            width: cell_width,
        };

        if cell_width == 2 {
            self.cells[index + 1] = Cell::Continuation;
        }
        Ok(())
    }

    pub fn get(&self , x: usize , y: usize) -> Option<&Cell> {
        let index = self.index(x, y)?;
        self.cells.get(index)
    }

    pub fn clear(&mut self) {
        self.cells.fill(Cell::Empty);
    }

        pub fn draw_line(
        &mut self,
        x0: usize,
        y0: usize,
        x1: usize,
        y1: usize,
        grapheme: &str,
    ) -> Result<(), String> {
        if self.index(x0, y0).is_none() || self.index(x1, y1).is_none() {
            return Err("Line endpoint is outside the canvas".to_string());
        }

        let mut x = x0 as i64;
        let mut y = y0 as i64;
        let target_x = x1 as i64;
        let target_y = y1 as i64;

        let dx = (target_x - x).abs();
        let dy = (target_y - y).abs();

        let step_x = if x < target_x { 1 } else { -1 };
        let step_y = if y < target_y { 1 } else { -1 };

        let mut error = dx - dy;

        loop {
            self.set(x as usize, y as usize, grapheme)?;

            if x == target_x && y == target_y {
                break;
            }

            let doubled_error = 2 * error;

            if doubled_error > -dy {
                error -= dy;
                x += step_x;
            }

            if doubled_error < dx {
                error += dx;
                y += step_y;
            }
        }

        Ok(())
    }

    pub fn fill_rect(
        &mut self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        grapheme: &str,
    ) -> Result<(), String> {
        if x > self.width
            || y > self.height
            || width > self.width - x
            || height > self.height - y
        {
            return Err("Rectangle extends outside the canvas".to_string());
        }

        for row in y..y + height {
            for column in x..x + width {
                self.set(column, row, grapheme)?;
            }
        }

        Ok(())
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_horizontal_line() {
        let mut canvas = Canvas::new(10, 5);

        canvas.draw_line(1, 2, 5, 2, "#").unwrap();

        for x in 1..=5 {
            assert_eq!(
                canvas.get(x, 2),
                Some(&Cell::Grapheme {
                    text: "#".to_string(),
                    width: 1,
                })
            );
        }
    }

    #[test]
    fn draws_diagonal_line() {
        let mut canvas = Canvas::new(5, 5);

        canvas.draw_line(0, 0, 4, 4, "*").unwrap();

        for i in 0..5 {
            assert_eq!(
                canvas.get(i, i),
                Some(&Cell::Grapheme {
                    text: "*".to_string(),
                    width: 1,
                })
            );
        }
    }

    #[test]
    fn fills_rectangle() {
        let mut canvas = Canvas::new(10, 10);

        canvas.fill_rect(2, 3, 4, 2, "@").unwrap();

        for y in 3..5 {
            for x in 2..6 {
                assert_eq!(
                    canvas.get(x, y),
                    Some(&Cell::Grapheme {
                        text: "@".to_string(),
                        width: 1,
                    })
                );
            }
        }

        assert_eq!(canvas.get(1, 3), Some(&Cell::Empty));
        assert_eq!(canvas.get(6, 3), Some(&Cell::Empty));
    }

    #[test]
    fn creates_empty_canvas() {
        let canvas = Canvas::new(10, 5);

        assert_eq!(canvas.get(0, 0), Some(&Cell::Empty));
        assert_eq!(canvas.get(9, 4), Some(&Cell::Empty));
        assert_eq!(canvas.get(10, 0), None);
    }

    #[test]
    fn places_ascii_character() {
        let mut canvas = Canvas::new(10, 5);

        assert!(canvas.set(2, 1, "A").is_ok());

        assert_eq!(
            canvas.get(2, 1),
            Some(&Cell::Grapheme {
                text: "A".to_string(),
                width: 1,
            })
        );
    }

    #[test]
    fn places_wide_unicode_character() {
        let mut canvas = Canvas::new(10, 5);

        assert!(canvas.set(2, 1, "界").is_ok());

        assert!(matches!(
            canvas.get(2, 1),
            Some(Cell::Grapheme { width: 2, .. })
        ));

        assert_eq!(
            canvas.get(3, 1),
            Some(&Cell::Continuation)
        );
    }

    #[test]
    fn rejects_out_of_bounds_placement() {
        let mut canvas = Canvas::new(5, 5);

        assert!(canvas.set(5, 0, "A").is_err());
        assert!(canvas.set(4, 0, "界").is_err());
    }

    #[test]
    fn clears_canvas() {
        let mut canvas = Canvas::new(5, 5);

        canvas.set(1, 1, "A").unwrap();
        canvas.clear();

        assert_eq!(canvas.get(1, 1), Some(&Cell::Empty));
    }
}
