use embedded_graphics::{
    draw_target::DrawTarget,
    geometry::{Point, Size},
    pixelcolor::{Rgb888, RgbColor},
    primitives::{PrimitiveStyle, Rectangle, StyledDrawable},
};
use embedded_graphics_simulator::{OutputSettings, SimulatorDisplay, Window};

pub fn draw_bars<D>(display: &mut D, colors: &bonsai::Colors<D::Color>) -> Result<(), D::Error>
where
    D: DrawTarget,
{
    let bars = [
        colors.trunk,
        colors.leaf,
        colors.pot,
        colors.ground,
        colors.background,
    ];

    let bounding_box = display.bounding_box();
    let bounding_box_size = bounding_box.size;

    let width = bounding_box_size.width;
    let height = bounding_box_size.height;

    let bars_count = bars.len() as u32;

    for (index, color) in bars.into_iter().enumerate() {
        let index = index as u32;

        let start = index * width / bars_count;
        let end = (index + 1) * width / bars_count;

        let top_left_point = Point::new(start as i32, 0);
        let rectangle_size = Size::new(end - start, height);
        let rectangle_style = PrimitiveStyle::with_fill(color);

        let rectangle = Rectangle::new(top_left_point, rectangle_size);

        rectangle.draw_styled(&rectangle_style, display)?;
    }

    Ok(())
}

fn main() {
    let mut display = SimulatorDisplay::new(Size::new(400, 400));
    display.clear(Rgb888::WHITE);

    let colors = bonsai::Colors {
        background: Rgb888::new(255, 255, 255),
        ground: Rgb888::new(255, 255, 0),
        pot: Rgb888::new(0, 0, 255),
        trunk: Rgb888::new(0, 0, 0),
        leaf: Rgb888::new(0, 255, 0),
    };

    draw_bars(&mut display, &colors).unwrap();

    Window::new("Bonsai Hello world", &OutputSettings::default()).show_static(&display);
}
