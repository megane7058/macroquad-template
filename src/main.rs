use macroquad::window;

#[macroquad::main("Macroquad Template")]
async fn main() {
    loop {
        window::next_frame().await
    }
}
