
use crate::paddle::Paddle;
pub struct Ball {
    pub x: f64,
    pub y: f64,
    pub vx: f64, // Velocity X (cells per second)
    pub vy: f64, // Velocity Y (cells per second)
    pub radius: f64, 
}

impl Ball {
    pub fn new(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            vx: 28.0,  // Initial horizontal speed
            vy: -20.0, // Initial vertical speed (moving up)
            radius: 0.5,
        }
    }

    pub fn update(&mut self, dt: f64) {
        self.x += self.vx * dt;
        self.y += self.vy * dt;
    }

    pub fn bounce_walls(&mut self, width: u16, height: u16) -> bool {
        // Bounce off Left/Right walls
        if self.x <= 0.0 || self.x >= (width as f64 - 1.0) {
            self.vx = -self.vx;
        }
        // Bounce off Top wall
        if self.y <= 0.0 {
            self.vy = -self.vy;
        }
        // Bottom wall (for now, just bounce so we can test, 
        // later this will be "Game Over")
        if self.y >= (height as f64 - 1.0) {
            return true; // Signal that we hit the floor
        }
        false
    }

    pub fn check_paddle_collision(&mut self, paddle: &Paddle) {
      let ball_x = self.x as u16;
      let ball_y = self.y as u16;
      
      // Check if ball is at the same row as the paddle
      if ball_y == paddle.y {
          // Check if ball's X is within the paddle's width
          if ball_x >= paddle.x as u16 && ball_x <= (paddle.x as u16 + paddle.width) {
              // Reverse Y direction
              self.vy = -self.vy.abs(); // Ensure it always goes UP after hitting paddle
              
              // Optional: Add some "spin" based on where it hit the paddle
              let hit_pos = (self.x - paddle.x) / paddle.width as f64;
              self.vx += (hit_pos - 0.5) * 10.0; 
          }
      }
  }
}