#![deny(unsafe_code)]
#![no_main]
#![no_std]

use cortex_m_rt::entry;
use embedded_hal::{delay::DelayNs, digital::InputPin};
use microbit::{display::blocking::Display, hal::Timer, Board};
use panic_rtt_target as _;

const LIGHT_TIMER: u32 = 100;

struct Coordinate {
    x: usize,
    y: usize,
}

impl Coordinate {
    const MAX: usize = 5;

    fn all() -> impl Iterator<Item = Self> + Clone {
        (0..Self::MAX).flat_map(|y| (0..Self::MAX).map(move |x| Self { x, y }))
    }
}

fn display_led(
    display: &mut Display,
    coordinate: Coordinate,
    duration: u32,
    timer: &mut impl DelayNs,
) {
    let mut new_leds = [[0; Coordinate::MAX]; Coordinate::MAX];

    new_leds[coordinate.y][coordinate.x] = 1;

    display.show(timer, new_leds, duration);
    display.clear();
    timer.delay_ms(duration / 4);
}
#[entry]
fn main() -> ! {
    let board = Board::take().unwrap();

    let mut timer = Timer::new(board.TIMER0);
    let mut display = Display::new(board.display_pins);

    let mut coordinates = Coordinate::all().cycle();

    let mut a_button = board.buttons.button_a;
    let mut is_paused = false;
    let mut was_pressed = false;

    loop {
        let is_pressed = a_button.is_low().unwrap();

        if is_pressed && !was_pressed {
            is_paused.toggle();
        }
        was_pressed = is_pressed;

        if !is_paused {
            let coordinate = coordinates.next().unwrap();
            display_led(&mut display, coordinate, LIGHT_TIMER, &mut timer);
        }
    }
}
