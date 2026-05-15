use std::collections::HashSet;

use sdl2::{self, EventPump, keyboard::Keycode};

pub struct Input {
    event_pump: EventPump,
    pressed_keys: HashSet<Keycode>,
    released_keys: HashSet<Keycode>,
    hold_keys: HashSet<Keycode>,
}

impl Input {
    pub fn init(sdl: &sdl2::Sdl) -> Self {
        let event_pump = sdl.event_pump().expect("Could not create an event pump");
        Self { 
            event_pump,
            pressed_keys: HashSet::new(),
            released_keys: HashSet::new(),
            hold_keys: HashSet::new(), 
        }
    }

    pub fn update(&mut self) -> bool {
        self.pressed_keys.clear();
        self.hold_keys.clear();
        for event in self.event_pump.poll_iter() {
            match event {
                sdl2::event::Event::Quit { .. } => {return false;},
                sdl2::event::Event::KeyDown {
                    keycode: Some(Keycode::ESCAPE),
                    repeat: false,
                    ..
                } => {return false;},
                sdl2::event::Event::KeyDown {
                    keycode: Some(key),
                    repeat: false,
                    ..
                } => {
                    self.hold_keys.insert(key);
                    self.pressed_keys.insert(key);
                },
                sdl2::event::Event::KeyUp{
                    keycode: Some(key), 
                    repeat: false,
                    ..
                } => {
                    self.released_keys.remove(&key);
                    self.released_keys.insert(key);
                }
                _ => {},
            };
        };
        return true;
    }

    pub fn is_key_pressed(&self, key: Keycode) -> bool {
        self.pressed_keys.contains(&key)
    }
    pub fn is_key_released(&self, key: Keycode) -> bool {
        self.released_keys.contains(&key)
    }
    pub fn is_key_hold(&self, key: Keycode) -> bool {
        self.hold_keys.contains(&key)
    }
}
