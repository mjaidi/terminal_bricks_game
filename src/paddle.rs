pub struct Paddle {
    pub x: f64,       // Horizontal position
    pub y: u16,       // Vertical position (usually fixed near the bottom)
    pub width: u16,   
    pub speed: f64,   
}

impl Paddle {
    pub fn new(screen_width: u16, screen_height: u16) -> Self {
        let width = 10;
        Self {
            // Center the paddle initially
            x: (screen_width / 2 - width / 2) as f64,
            y: screen_height - 2, // 2 rows up from the bottom
            width,
            speed: 160.0, // Units per second
        }
    }

    pub fn move_left(&mut self, dt: f64) {
        self.x -= self.speed * dt;
    }

    pub fn move_right(&mut self, dt: f64) {
        self.x += self.speed * dt;
    }

    // Keep the paddle within the terminal walls
    pub fn clamp(&mut self, screen_width: u16) {
        if self.x < 0.0 {
            self.x = 0.0;
        } else if self.x + (self.width as f64) > screen_width as f64 {
            self.x = (screen_width - self.width) as f64;
        }
    }
}