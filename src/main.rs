use std::{io::{self, Write}, time::{Duration, Instant}};

use crossterm::{
    cursor::{Hide, MoveTo, Show}, event::{self, Event, KeyCode, KeyEvent}, execute, style::Print, terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode}
};

const WIDTH: u16 = 40;
const HEIGHT: u16 = 20;
const TICK_RATE: Duration = Duration::from_millis(150);

#[derive(Clone, Copy)]
struct Position {
    x: u16,
    y: u16,
}

struct Snake {
    body: Vec<Position>,
    direction: Direction,
}

#[derive(Debug, PartialEq)]
enum Direction {
    Up, Down, Left, Right,
}

impl Snake {
    fn new() -> Self {
        Snake { 
            body: vec![
                Position {x: WIDTH / 2, y: HEIGHT / 2},
                Position {x: WIDTH / 2 - 1, y: HEIGHT / 2},
                Position {x: WIDTH / 2 - 2, y: HEIGHT / 2},
            ],
            direction: Direction::Right,
        }
    }

    fn change_direction(&mut self, new_direction: Direction) {
        let opposite_direction = match self.direction {
            Direction::Down => Direction::Up,
            Direction::Up => Direction::Down,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left
        };

        if new_direction != opposite_direction {
            self.direction = new_direction;
        }
    }

    fn move_forward(&mut self) {
        let head = self.body[0];

        let new_head = match self.direction {
            Direction::Up => Position {x: head.x, y: head.y - 1},
            Direction::Down => Position { x: head.x, y: head.y + 1 },
            Direction::Left => Position { x: head.x - 1, y: head.y },
            Direction::Right => Position { x: head.x + 1, y: head.y}
        };

        self.body.insert(0, new_head);
        self.body.pop();
    }
}

fn main() -> io::Result<()> {
    let mut stdout = io::stdout();

    enable_raw_mode()?;
    execute!(stdout, Clear(ClearType::All), Hide)?;

    let mut snake = Snake::new();
    let mut last_tick = Instant::now();

    draw_board(&mut stdout);
    draw_snake(&mut stdout, &snake)?;

    execute!(stdout, MoveTo(0, HEIGHT + 3))?;

    execute!(stdout, Print("Use arrow keys to change the direction. Press 'q' to quit"))?;

    loop {
        if event::poll(Duration::from_millis(10))? {
            if let Event::Key(KeyEvent{code, ..}) = event::read()? {
                match code {
                    KeyCode::Up =>snake.change_direction(Direction::Up),
                    KeyCode::Down => snake.change_direction(Direction::Down),
                    KeyCode::Left => snake.change_direction(Direction::Left),
                    KeyCode::Right => snake.change_direction(Direction::Right),
                    KeyCode::Char('q') => break,
                    _ => {}
                };

                execute!(stdout, MoveTo(0, HEIGHT + 4))?;
                execute!(stdout, Print(format!("Current direction: {:?}   ", snake.direction)))?;

                stdout.flush()?;
            }
        }

        if last_tick.elapsed() >= TICK_RATE {
            snake.move_forward();

            for y in 1..HEIGHT {
                for x in 1..WIDTH {
                    execute!(stdout, MoveTo(x, y), Print(" "))?;
                }
            }

            draw_snake(&mut stdout, &snake)?;

            last_tick = Instant::now();
        }
    };

    std::thread::sleep(Duration::from_secs(5));
    execute!(stdout, Show)?;

    disable_raw_mode()?;

    Ok(())
}


fn draw_board(stdout: &mut io::Stdout) -> io::Result<()> {
    // draw the top border
    execute!(stdout, MoveTo(0, 0))?;
    execute!(stdout, Print("┌"))?;
    for _ in 0..WIDTH {
        execute!(stdout, Print("─"))?;
    }
    execute!(stdout, Print("┐"))?;

    // draw the left&right border
    for y in 1..HEIGHT {
        execute!(stdout, MoveTo(0, y), Print("│"))?;
        execute!(stdout, MoveTo(WIDTH+1, y), Print("│"))?;
    }


    // // draw the bottom border
    execute!(stdout, MoveTo(0, HEIGHT))?;
    execute!(stdout, Print("└"))?;
    for _ in 0..WIDTH {
        execute!(stdout, Print("─"),)?;
    }
    execute!(stdout, Print("┘"))?;

    stdout.flush()?;

    Ok(())
}

fn draw_snake(stdout: &mut io::Stdout, snake: &Snake) -> io::Result<()> {
    for (i, element) in snake.body.iter().enumerate() {
        execute!(stdout, MoveTo(element.x + 1, element.y + 1))?;

        // draw the head differently
        if i == 0 {
            execute!(stdout, Print("◉"))?; // head
        } else {  
            execute!(stdout, Print("◯"))?; // body
        }
    }

    stdout.flush()?;

    Ok(())
}

// symbols
// ─ │ ┌  ┐  └  ┘
// ┌─────┐
// │ ◯◯◯◯│
// │ ◯  ◉│
// └─────┘
// ◯  ◉
//