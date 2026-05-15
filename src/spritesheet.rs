use std::rc::Rc;
use sdl2 as s;
use sdl2::image::LoadTexture;
use std::collections::HashMap;
use sdl2::render::TextureCreator;
use sdl2::video::WindowContext;

pub struct Spritesheet<'a> {
    name:String,
    sheets:std::collections::HashMap<String, Rc<s::render::Texture<'a>>>,
    creator:&'a TextureCreator<WindowContext>,
}

impl<'a> Spritesheet<'a> {
    pub fn new(name: &str, creator: &'a TextureCreator<WindowContext>) -> Self {
        Self{
            name: name.to_string(),
            sheets: HashMap::new(),
            creator,
        }

    }

    pub fn load(&mut self, file_name:&str) -> Rc<s::render::Texture<'a>>{
    // pub fn load(&mut self, file_name:&str, creator:&'a TextureCreator<WindowContext>) -> Rc<s::render::Texture<'a>>{
        if let Some(texture) = self.sheets.get(file_name) {
            texture.clone()
        } else {
            let tex = Rc::new(self.creator.load_texture(file_name).expect("Could not load texture"));
            let ret = tex.clone();
            self.sheets.insert(file_name.to_string() , tex);
            ret
        }
        
    }
}

