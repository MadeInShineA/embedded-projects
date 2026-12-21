use embedded_graphics::{
    draw_target::DrawTarget,
    geometry::Size,
    pixelcolor::{Rgb888, RgbColor},
};
use embedded_graphics_simulator::{OutputSettings, SimulatorDisplay, Window};

fn main() {
    let mut display = SimulatorDisplay::new(Size::new(400, 400));
    display.clear(Rgb888::WHITE);

    bonsai::draw_hello(&mut display).unwrap();

    Window::new("Bonsai Hello world", &OutputSettings::default()).show_static(&display);
}
