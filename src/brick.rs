pub struct Brick {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub active: bool,
}

impl Brick {
    pub fn new(x: usize, y: usize) -> Self {
        Self {
            x,
            y,
            width: 6, // You can adjust this to make bricks wider/narrower
            active: true,
        }
    }
}