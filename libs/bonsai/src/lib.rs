#![no_std]
use embedded_graphics::{
    Drawable,
    draw_target::DrawTarget,
    geometry::Point,
    mono_font::{MonoTextStyle, ascii::FONT_10X20},
    pixelcolor::{Rgb888, RgbColor},
    text::Text,
};

pub struct Colors<C> {
    pub trunk: C,
    pub leaf: C,
    pub pot: C,
    pub ground: C,
    pub background: C,
}

pub fn draw_hello<D>(display: &mut D) -> Result<(), D::Error>
where
    D: DrawTarget<Color = Rgb888>,
{
    let style = MonoTextStyle::new(&FONT_10X20, Rgb888::BLACK);
    Text::with_alignment(
        "Hello world!",
        Point::new(200, 200),
        style,
        embedded_graphics::text::Alignment::Center,
    )
    .draw(display)?;

    Ok(())
}
