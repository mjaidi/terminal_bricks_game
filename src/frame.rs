
use crossterm::{
    cursor::MoveTo,
    style::Print,
    QueueableCommand, // Better for performance than execute! in a loop
};

use std::io::{self, Write};

pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Vec<char>>,
}

impl Frame {
    pub fn new(width: usize, height: usize) -> Self {
        // Initialize the grid with spaces
        let cells = vec![vec![' '; width]; height];
        Self { width, height, cells }
    }

    pub fn clear(&mut self) {
        for row in self.cells.iter_mut() {
            for cell in row.iter_mut() {
                *cell = ' ';
            }
        }
    }

    pub fn set(&mut self, x: usize, y: usize, c: char) {
        if x < self.width && y < self.height {
            self.cells[y][x] = c;
        }
    }

    // Draw a string of characters (like the paddle)
    pub fn draw_string(&mut self, x: usize, y: usize, s: &str) {
        for (i, c) in s.chars().enumerate() {
            self.set(x + i, y, c);
        }
    }
}

pub fn render_frame(stdout: &mut io::Stdout, frame: &Frame, width: usize, height: usize) -> io::Result<()> {
    stdout.queue(MoveTo(0, 0))?;
    let mut output = String::with_capacity(width * height);
    for row in &frame.cells {
        let s: String = row.iter().collect();
        output.push_str(&s);
    }
    stdout.queue(Print(output))?;
    stdout.flush()
}