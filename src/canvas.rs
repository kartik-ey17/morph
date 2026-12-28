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

#[derive[Debug]]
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
            cells: vec![Cell::Empty; total_cells]
        }
    }
    pub fn set(
        &mut self,
        xt: usize,
        y: usize,
        grapheme: &str,
    ) -> Result <() , String> {

    }

    pub fn get(&self , x: usize , y: usize) -> Option<&Cell> {

    }

    pub fn clear(&mut self) {

    }
}