//! `cargo run --release --example speed`
use qthe::{tally, Cell, Timbre};
use std::{hint::black_box, time::Instant};

fn main() {
    const N: usize = 1 << 15;
    let mut s = 7u64;
    let mut roll = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 20) as u8
    };
    let weights: Vec<Cell> = (0..N).map(|_| Cell(roll() % 192)).collect();
    let voices: Vec<Timbre> = (0..N).map(|_| Timbre::from_bits(roll())).collect();
    let plain_w: Vec<i8> = weights
        .iter()
        .map(|w| tally(&[*w], &[Timbre::Attract]).net as i8)
        .collect();
    let plain_v: Vec<i8> = voices
        .iter()
        .map(|&v| tally(&[Cell::signed(1)], &[v]).net as i8)
        .collect();
    let time = |name: &str, f: &dyn Fn() -> i64| {
        let best = (0..2000).map(|_| {
            let t = Instant::now();
            black_box(f());
            t.elapsed().as_secs_f64()
        });
        println!(
            "{name:<40} {:>5.2} billion a second",
            N as f64 / best.fold(f64::MAX, f64::min) / 1e9
        );
    };
    time("balance and doubt", &|| {
        let v = tally(black_box(&weights), black_box(&voices));
        v.net + v.doubt
    });
    time("a plain product of bytes, no doubt", &|| {
        let (w, v) = (black_box(&plain_w), black_box(&plain_v));
        w.iter()
            .zip(v)
            .map(|(&w, &v)| i32::from(w) * i32::from(v))
            .sum::<i32>()
            .into()
    });
}
