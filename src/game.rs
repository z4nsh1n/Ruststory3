use std::rc::Rc;

use sdl2::rect::Rect;
use sdl2::render::{Canvas, Texture, TextureCreator};
use sdl2::video::{Window, WindowContext};
use sdl2::{self as s, keyboard::Keycode};

use crate::input;
use crate::spritesheet::Spritesheet;

pub struct Game<'a> {
    running: bool,
    input: input::Input,
    canvas: Canvas<Window>,
    player: Rc<Texture<'a>>,
    tex_creator:TextureCreator<WindowContext>,
}

impl<'a> Game<'a> {
    pub fn run(&mut self) {
        while self.running {
            let dtime = std::time::Instant::now();
            self.running = self.input.update();
            if self.input.is_key_pressed(Keycode::Q) {
                self.running = false
            }
            self.draw();
            // self.update();
            std::println!("time: {:#?}", dtime.elapsed());
        }
    }
    fn draw(&mut self) {
        self.canvas.clear();
        // if select {
        //     let _ = canvas.copy(&player, Some(Rect::new(0,0,16,16)), None);
        // } else {
        //     let _ = canvas.copy(&items, Some(Rect::new(0,0,16,16)), None);
        // }
        // canvas.copy(&sprite_tex, None, Rect::new(100, 100, 32, 32));
        // let _ = canvas.copy(&player, Some(Rect::new(0,0,16,16)), None);
        self.canvas.present();
    }
    fn update(&self) {
        todo!()
    }
    pub fn init() -> Self {
        let sdl = s::init().expect("Could not initialize SDL");
        let input = input::Input::init(&sdl);

        let _ = s::image::init(s::image::InitFlag::PNG);
        let video = sdl.video().expect("Could not create videosystem");
        let window = video
            .window("Hello world", 800, 600)
            .build()
            .expect("Could not create window");
        let mut canvas = window
            .into_canvas()
            .accelerated()
            .build()
            .expect("Could not create a canvas");
        let tex_creator = canvas.texture_creator();
        // let mut sheet = Spritesheet::new("player", &self.tex_creator);
        // let player = sheet.load("data/MyChar.png");
        // let player = sheet.load("data/MyChar.png", &tex_creator);
        // let items = sheet.load("data/ItemImage.png", &tex_creator);
        let mut sprite_tex = tex_creator
            .create_texture(
                Some(sdl2::pixels::PixelFormatEnum::RGB888),
                sdl2::render::TextureAccess::Target,
                16,
                16,
            )
            .unwrap();
        // canvas
        //     .with_texture_canvas(&mut sprite_tex, |c| {
        //         let _ = c.copy(&player, Rect::new(0, 0, 16, 16), Rect::new(0, 0, 16, 16));
        //     })
        //     .unwrap();
        Self {
            running: true,
            input,
            canvas,
            player,
            tex_creator,
        }
    }
}
