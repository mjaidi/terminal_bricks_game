
use crossterm::{
    terminal::{size},
    event::{self, Event, KeyCode},
};

use std::io::{self};
use std::time::{Duration, Instant};
use crate::paddle::Paddle;
use crate::ball::Ball;
use crate::frame::Frame;
use crate::brick::Brick;

fn update_game_logic(
    ball: &mut Ball,
    paddle: &mut Paddle,
    bricks: &mut Vec<Brick>,
    dt: f64,
    w: u16,
    h: u16,
) -> GameState {
    ball.update(dt);
    
    // Check brick collisions
    for brick in bricks.iter_mut() {
        if brick.active {
            let ball_x = ball.x as usize;
            let ball_y = ball.y as usize;

            // Simple collision: Is the ball inside the brick's rectangle?
            if ball_y == brick.y && ball_x >= brick.x && ball_x < (brick.x + brick.width) {
                brick.active = false;
                ball.vy = -ball.vy; // Bounce!
                
                // Break after hitting one brick per frame to prevent weird double-hit bugs
                break; 
            }
        }
    }

    // Check wall collisions
    if ball.bounce_walls(w, h) {
        return GameState::GameOver;
    }

    // Check paddle collision
    ball.check_paddle_collision(&paddle);
    paddle.clamp(w);

    // Check win condition
    if bricks.iter().all(|b| !b.active) {
        return GameState::Won;
    }

    GameState::Playing
}

fn render_game(
    frame: &mut Frame,
    ball: &Ball,
    paddle: &Paddle,
    bricks: &Vec<Brick>,
) {
    frame.clear();

    // Draw Paddle
    frame.draw_string(paddle.x as usize, paddle.y as usize, &"█".repeat(paddle.width as usize));

    // Draw Ball
    frame.set(ball.x as usize, ball.y as usize, '●');

    // Draw Bricks
    for brick in bricks {
        if brick.active {
            let brick_visual = &"█".repeat(brick.width);
            frame.draw_string(brick.x, brick.y, &brick_visual);
        }
    }
}

enum GameState {
    Playing,
    GameOver,
    Won,
}

pub fn run_game(stdout: &mut io::Stdout) -> io::Result<()> {
    let (w, h) = size()?;
    let width = w as usize;
    let height = h as usize;

    let mut frame = Frame::new(width, height);
    let mut paddle = Paddle::new(w, h);
    let mut ball = Ball::new((w / 2) as f64, (h - 4) as f64);

    let mut bricks = Vec::new();
    let brick_rows = 4;
    let brick_width = 6;
    let padding = 2;

    for row in 0..brick_rows {
        // Start at row 2 to leave some space at the top
        for col in (padding..(width - padding - brick_width)).step_by(brick_width + 1) {
            bricks.push(Brick::new(col, row + 2));
        }
    }

    let mut last_tick = Instant::now();
    loop {
        let now = Instant::now();
        let dt = now.duration_since(last_tick).as_secs_f64();
        last_tick = now;

        // --- 1. INPUT ---
        if event::poll(Duration::from_millis(0))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Esc | KeyCode::Char('q') => return Ok(()),
                    KeyCode::Left | KeyCode::Char('h') => paddle.move_left(dt),
                    KeyCode::Right | KeyCode::Char('l') => paddle.move_right(dt),
                    _ => {}
                }
            }
        }

        // --- 2. LOGIC ---
        let game_state = update_game_logic(&mut ball, &mut paddle, &mut bricks, dt, w, h);
        
        match game_state {
            GameState::GameOver => {
                frame.clear();
                let msg = " GAME OVER - Press any key to exit ";
                frame.draw_string(width / 2 - msg.len() / 2, height / 2, msg);
                crate::frame::render_frame(stdout, &frame, width, height)?;
                let _ = event::read();
                return Ok(());
            }
            GameState::Won => {
                frame.clear();
                let msg = " YOU WIN! CONGRATULATIONS! ";
                frame.draw_string(width / 2 - msg.len() / 2, height / 2, msg);
                crate::frame::render_frame(stdout, &frame, width, height)?;
                let _ = event::read();
                return Ok(());
            }
            GameState::Playing => {}
        }

        // --- 3. RENDER ---
        render_game(&mut frame, &ball, &paddle, &bricks);
        crate::frame::render_frame(stdout, &frame, width, height)?;


        // Limit the loop speed to avoid 100% CPU usage
        std::thread::sleep(Duration::from_millis(32));
    }
}