use std::{io::{self, Write, Stdout, stdout}, time::Duration };
use crossterm::{
   queue, style::Print, 
   event::{read, Event, KeyCode, KeyModifiers},
   terminal::{enable_raw_mode, Clear, ClearType, WindowSize, window_size}, cursor::{MoveTo, self}, event::poll,
};

struct Window {
    width: u16,
    height: u16,
    cursor: Cursor,
    buffer: Vec<u8>,
}

impl Window {
    fn new(size: WindowSize) -> Self {
        let rows = size.rows;
        let columns = size.columns;
        Window { 
            height: rows,
            width: columns,
            cursor: Cursor { 
                position: Position { x: 0, y: 0 }
            },
            buffer: Vec::with_capacity((rows * columns).into()),
        }
    }

    fn render(&mut self, text: String, stdout: &mut impl Write) {
        let mut x = 0;
        let mut y = 0;


        for c in text.chars() {
            let index = x + y * self.width;
            match c {
                '\n' => {
                    y += 1;
                }
                _ => {
                    self.buffer.insert(index.into(), c as u8);
                }
            }

            x += 1;

            if x >= self.width {
                x = 0;
                y += 1;
            }
        }

        let old_pos = self.cursor.position.clone();
        self.move_cursor(0, 0, stdout);
        queue!(stdout, Print(text)).unwrap();
        self.move_cursor(old_pos.x, old_pos.y, stdout);
    }

    fn show(&self, stdout: &mut impl Write){
        let mut x = 0;
        let mut y = 0;


        for c in self.buffer.iter() {
            
            queue!(stdout, MoveTo(x, y)).unwrap();
            queue!(stdout, Print(*c as char)).unwrap();

            x += 1;
            if x >= self.width {
                x = 0;
                y += 1;
            }
        }
    }

    fn clear(&mut self, stdout: &mut impl Write){
        self.buffer.clear();
        queue!(stdout, Clear(ClearType::All)).unwrap();
    }

    fn move_cursor(&mut self, x:u16, y:u16, stdout: &mut impl Write){
        if x < self.width && y < self.height {
            self.cursor.position = Position::new(x, y); 
            queue!(stdout, MoveTo(x, y)).unwrap();
        } 
    }
    fn move_cursor_up(&mut self, stdout: &mut impl Write){
        if self.cursor.position.y >= 1 {
            self.move_cursor(self.cursor.position.x, self.cursor.position.y - 1, stdout);
        }
    }
    fn move_cursor_down(&mut self, stdout: &mut impl Write){
        self.move_cursor(self.cursor.position.x, self.cursor.position.y + 1, stdout);
    }
    fn move_cursor_left(&mut self, stdout: &mut impl Write){
        if self.cursor.position.x >= 1 {
            self.move_cursor(self.cursor.position.x - 1, self.cursor.position.y, stdout);
        }
    }
    fn move_cursor_right(&mut self, stdout: &mut impl Write){
        self.move_cursor(self.cursor.position.x + 1, self.cursor.position.y, stdout);
    }

    fn flush(&mut self, stdout: &mut impl Write) {
        stdout.flush().unwrap();
    }
}

struct Piece {
    buf_type: BufferType,
    start: usize,
    length: usize,
}


enum BufferType {
    Original,
    Add,
}

struct Buffer {
    original_buf: Vec<u8>,
    add_buf: Vec<u8>,
    piece_table: Vec<Piece>,
}

impl Buffer {
    fn append(&mut self, value: String) {
        self.piece_table.push(Piece {
            buf_type: BufferType::Add,
            start: self.add_buf.len(),
            length: value.len(),
        });
        self.add_buf.append(&mut Vec::from(value.as_bytes()));
    }

    fn read_all(&self) -> String {
        let mut result = String::new();
        for piece in self.piece_table.iter() {
            let text:Vec<u8> = match piece.buf_type {
                BufferType::Original => self.original_buf[piece.start..piece.start+piece.length].to_vec(),
                BufferType::Add => self.add_buf[piece.start..piece.start+piece.length].to_vec(),
            };

            result.push_str(String::from_utf8(text).unwrap().as_str());
        }

        result
    }

    fn new() -> Self {
        Buffer { 
            original_buf: Vec::new(),
            add_buf: Vec::new(),
            piece_table: Vec::new(),
        }
    }
}

struct Cursor {
    position: Position,
}

struct Position {
    x: u16,
    y: u16,
}

impl Clone for Position {
    fn clone(&self) -> Self {
        return Position {
            x: self.x,
            y: self.y,
        }
    }
}

impl Position {
    fn new(x: u16, y:u16) -> Self {
        Position {
            x,
            y, 
        }
    }
}

impl Cursor {
}

fn main() -> io::Result<()> {

    let mut stdout = stdout();

    enable_raw_mode().unwrap();

    let mut running = true;

    let window_size = window_size().unwrap();

    let mut window = Window::new(window_size);

    let mut buffer = Buffer::new();

    window.clear(&mut stdout);
    window.move_cursor(0, 0, &mut stdout);
    queue!(stdout, Print(buffer.read_all())).unwrap();
    window.flush(&mut stdout);

    while running {
        match read().unwrap() {
            Event::Key(event) => {
                let key_code = event.code;
                match key_code {
                    KeyCode::Char(char) => {
                        if event.modifiers.contains(KeyModifiers::CONTROL) {
                            match char {
                                'c' => {
                                    running = false;
                                },
                                'h' => {
                                    window.move_cursor_left(&mut stdout);
                                    queue!(stdout, Print("j".to_string())).unwrap();
                                    running = false;
                                },
                                'j' => {
                                    window.move_cursor_down(&mut stdout);
                                    queue!(stdout, Print("j".to_string())).unwrap();
                                    running = false;
                                },
                                'k' => {
                                    window.move_cursor_up(&mut stdout);
                                    queue!(stdout, Print("k".to_string())).unwrap();
                                    running = false;
                                },
                                'l' => {
                                    window.move_cursor_right(&mut stdout);
                                    queue!(stdout, Print("l".to_string())).unwrap();
                                    println!("anan");
                                },
                                _ => {

                                }
                            }
                        }
                        else {
                            buffer.append(char.to_string());
                            window.move_cursor_right(&mut stdout);
                        }
                    },
                    KeyCode::Up => {
                        window.move_cursor_up(&mut stdout);
                    }
                    KeyCode::Down => {
                        window.move_cursor_down(&mut stdout);
                    }
                    KeyCode::Left => {
                        window.move_cursor_left(&mut stdout);
                    }
                    KeyCode::Right => {
                        window.move_cursor_right(&mut stdout);
                    }
                    KeyCode::Enter => {
                        buffer.append("\n".to_string());
                    }
                    _ => {
                    }
                }
            },

            _ => {
            }
        }
        window.clear(&mut stdout);
        window.render(buffer.read_all(), &mut stdout);
        window.show(&mut stdout);
        window.flush(&mut stdout);
    }

    Ok(())
}
