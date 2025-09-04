use anyhow::Result;
use clap::Parser;
use log::{debug, info, trace};
use std::f64::consts::PI;
extern crate rayon;

use rayon::prelude::*;

//const ITERATIONS: usize = 10_000_000_000;
//const ITERATIONS: usize = 1_000_000_000;
//const ITERATIONS: usize = 100_000_000;
//const ITERATIONS: usize = 10_000_000;
const ITERATIONS: usize = 1_000_000;
//const ITERATIONS: usize = 100_000;
//const ITERATIONS: usize = 10_000;
//const ITERATIONS: usize = 1000;

/// A program that does things
#[derive(Parser, Debug)]
#[clap(version, about)]
struct Args {
    #[clap(short)]
    iterations: Option<u64>,
    #[clap(short, default_value = "")]
    s: Option<String>,
}

fn pi(iterations: u64, s: &str) -> f64 {
    let mut sum = 0f64;
    let s = String::from(s.to_owned());
    for i in 1..iterations {
        debug!("pi:i={}", i);
        let a = (-1f64).powf((i as f64) + 1f64);
        debug!("pi:a={}", a.to_string());
        let b = (2f64 * i as f64) - 1f64;
        debug!("pi:b={} {}", b.to_string(), i);
        debug!("pi:(a/b)={}", a / b);
        sum += a / b;
        debug!("pi:{}{}", s, sum);
    }

    sum * 4f64
}

fn par_pi(iterations: u64) -> f64 {
    let res: f64 = (1..iterations)
        .into_par_iter()
        .map(|i| {
            let a = (-1f64).powf((i as f64) + 1f64);
            let b = (2f64 * i as f64) - 1f64;
            a / b
        })
        .sum();

    debug!("pi_par:res:{}", res);
    res * 4f64
}

fn _integer_decode(val: f64) -> (u64, i16, i8) {
    let bits: u64 = f64::to_bits(val);
    let sign: i8 = if bits >> 63 == 0 { 1 } else { -1 };
    let mut exponent: i16 = ((bits >> 52) & 0x7ff) as i16;
    let mantissa = if exponent == 0 {
        (bits & 0xfffffffffffff) << 1
    } else {
        (bits & 0xfffffffffffff) | 0x10000000000000
    };

    exponent -= 1023 + 52;
    (mantissa, exponent, sign)
}

use std::num::ParseIntError;

pub fn decode_binary(s: &str) -> Result<Vec<u8>, ParseIntError> {
    (0..s.len())
        .step_by(9)
        .map(|i| u8::from_str_radix(&s[i..i + 8], 2))
        .collect()
}

fn println(s: &str) {
    println!("{}", s);
}
fn main() -> Result<()> {
  

 let log_level: String = std::env::var("RUST_LOG")
        .unwrap_or_else(|_| "default_value".to_string());
	println!("{:?}",log_level);
	//fn main() -> Result<(), ParseIntError> {
    let binary: &str = "01100111 01101110 01101111 01110011 01110100 01110010";
    debug!("{:}", String::from_utf8(decode_binary(binary)?).unwrap());

    let args = Args::parse();
    let iterations = args.iterations.unwrap_or(0);
    //let inputtext = '0'.to_string().repeat(iterations);
    //println!("{}", inputtext);
    let s = args.s.unwrap();

    let result_x = if pi(iterations.clone().try_into().unwrap(), &s) > PI {
        println("gt");
        pi(iterations.clone().try_into().unwrap(), &s)
    } else {
        println("lt");
        pi(iterations.clone().try_into().unwrap(), &s) * -1f64
    };

    let result_y = if pi(iterations.clone().try_into().unwrap(), &s) > PI {
        pi(iterations.clone().try_into().unwrap(), &s)
    } else {
        pi(iterations.clone().try_into().unwrap(), &s)
    };

    println!(
        "Original value: {}, Result: {}",
        pi(iterations.clone().try_into().unwrap(), &s),
        result_x
    );
    println!(
        "Original value: {}, Result: {}",
        pi(iterations.clone().try_into().unwrap(), &s),
        result_y
    );

    //println!("{:?}", std::f64::NAN);
    //println!("{:?}", integer_decode(std::f64::NAN));
    //println!("{:?}", std::f64::INFINITY);
    //println!("{:?}", integer_decode(std::f64::INFINITY));
    //println!("{:?}", std::f64::NEG_INFINITY);
    //println!("{:?}", integer_decode(std::f64::NEG_INFINITY));
    println!("pi = {:?}", pi(iterations.clone().try_into().unwrap(), &s));
    println!(
        "par_pi = {:?}",
        par_pi(iterations.clone().try_into().unwrap())
    );
    println!(
        "par_pi() / pi() = {:?}",
        par_pi(iterations.clone() as u64) / pi(iterations as u64, &s)
    );
    println!(
        "pi() / par_pi() = {:?}",
        pi(iterations as u64, &s) / par_pi(iterations as u64)
    );
    Ok(())
}
