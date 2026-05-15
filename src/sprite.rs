use sdl2::rect::Rect;
struct Vec2(i32, i32);

struct Sprite{
    pos:Vec2,
    width: u32,
    height: u32,
    src_rect: Rect,
    dst_rect: Rect,
    //texture: Texture<'a>????

}
