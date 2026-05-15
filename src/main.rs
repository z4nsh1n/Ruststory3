
mod game;
mod spritesheet;
mod input;
// struct Vec2(f32, f32);


trait Animate {
    fn draw(&self);
    fn next(&mut self, dt:u32);
}

fn main() {
    let mut new_game = game::Game::init();
    new_game.run();
}
