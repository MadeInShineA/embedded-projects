#![deny(unsafe_code)]
#![no_main]
#![no_std]

use cortex_m::delay::Delay;
use cortex_m_rt::entry;
use embedded_hal::{
    delay::DelayNs,
    digital::{InputPin, OutputPin},
};
use microbit::{
    Board,
    display::blocking::Display,
    hal::{Rng, Timer},
};
use panic_rtt_target as _;
use rtt_target::{rprintln, rtt_init_print};

const DISPLAY_POLL_INTERVAL: u32 = 10;

const LIGHT_TIMER: u32 = 100;

const BEEPING_SOUND_DURATION: u32 = 10;
const HIGH_SCORE_LED_DURATION: u32 = 10 * LIGHT_TIMER;

const OFF_LED_MATRIX: [[u8; 5]; 5] = [
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
];

const HIGH_SCORE_LED_MATRIX: [[u8; 5]; 5] = [
    [1, 1, 0, 1, 1],
    [1, 1, 0, 1, 1],
    [0, 0, 0, 0, 0],
    [1, 0, 0, 0, 1],
    [0, 1, 1, 1, 0],
];
enum State {
    On,
    Off,
}

struct Coordinate {
    x: u8,
    y: u8,
}

impl Coordinate {
    fn new(x: u8, y: u8) -> Option<Coordinate> {
        (x < 5 && y < 5).then_some(Coordinate { x, y })
    }
}

fn random_time_to_wait(rng: &mut Rng) -> u32 {
    // Random number between 1 and 17;
    let value = 1 + (rng.random_u8() % 16);

    value as u32 * LIGHT_TIMER
}

fn random_index(rng: &mut Rng) -> u8 {
    loop {
        let value = rng.random_u8();

        // Accept 0..=254: exactly 51 values map to each result.
        if value != u8::MAX {
            return value % 5;
        }
    }
}

fn random_coordinate(rng: &mut Rng) -> Coordinate {
    let row = random_index(rng);
    let column = random_index(rng);

    Coordinate::new(row, column).expect("random_index always returns a value in 0..5")
}

fn turn_on(timer: &mut impl DelayNs, display: &mut Display, coordinate: &Coordinate) {
    let mut leds = [[0; 5]; 5];

    leds[coordinate.y as usize][coordinate.x as usize] = 1;

    display.show(timer, leds, DISPLAY_POLL_INTERVAL);
}

fn beep(
    timer: &mut impl DelayNs,
    speaker: &mut impl OutputPin,
    frequency_hz: u32,
    duration_ms: u32,
) {
    let half_period_us = 1_000_000 / (2 * frequency_hz);
    let cycles = frequency_hz * duration_ms / 1_000;

    for _ in 0..cycles {
        speaker.set_high().unwrap();
        timer.delay_us(half_period_us);

        speaker.set_low().unwrap();
        timer.delay_us(half_period_us);
    }

    speaker.set_low().unwrap();
}

#[entry]
fn main() -> ! {
    rtt_init_print!();

    let board = Board::take().unwrap();

    let mut timer = Timer::new(board.TIMER0);

    let mut stopwatch = Timer::new(board.TIMER1);
    stopwatch.start(u32::MAX);

    let mut display = Display::new(board.display_pins);

    let mut a_button = board.buttons.button_a;
    let mut speaker = board
        .speaker_pin
        .into_push_pull_output(microbit::hal::gpio::Level::Low);

    let mut high_score: u32 = u32::MAX;
    let mut start_time = 0;

    let mut random_number_generator = Rng::new(board.RNG);

    let mut state = State::Off;

    let mut coordinate_to_show = random_coordinate(&mut random_number_generator);

    loop {
        let a_button_is_pressed = a_button.is_low().unwrap();
        match (&state, a_button_is_pressed) {
            (State::Off, _) => {
                display.clear();

                let time_to_wait = random_time_to_wait(&mut random_number_generator);

                display.show(&mut timer, OFF_LED_MATRIX, time_to_wait);

                coordinate_to_show = random_coordinate(&mut random_number_generator);

                start_time = stopwatch.read();
                beep(&mut timer, &mut speaker, 440, BEEPING_SOUND_DURATION);

                state = State::On;
            }
            (State::On, false) => {
                turn_on(&mut timer, &mut display, &coordinate_to_show);
            }
            (State::On, true) => {
                let ellapsed_time = stopwatch.read().wrapping_sub(start_time);

                if ellapsed_time < high_score {
                    high_score = ellapsed_time;
                    rprintln!("New high score: {} ms", high_score / 1000);

                    display.show(&mut timer, HIGH_SCORE_LED_MATRIX, HIGH_SCORE_LED_DURATION);
                } else {
                    rprintln!("Time: {} ms", ellapsed_time / 1000);
                }
                state = State::Off;
            }
        };
    }
}
