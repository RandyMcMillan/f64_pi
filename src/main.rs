use std::mem;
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

fn pi() -> f64 {
    let mut sum = 0f64;
    for i in 1..ITERATIONS {
        //println!("{}",i);
        let a = (-1f64).powf((i as f64) + 1f64);
        //println!("{}",a);
        let b = (2f64 * i as f64) - 1f64;
        //println!("{}",b);
        //println!("{}",a/b);
        sum += a / b;
        //println!("{}",sum);
    }

    sum * 4f64
}

fn par_pi() -> f64 {
    let res: f64 = (1..ITERATIONS).into_par_iter()
        .map(|i| {
            let a = (-1f64).powf((i as f64) + 1f64);
            let b = (2f64 * i as f64) - 1f64;
            a / b
        })
        .sum();

    res * 4f64
}

fn integer_decode(val: f64) -> (u64, i16, i8) {
    let bits: u64 = unsafe { mem::transmute(val) };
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

use std::{num::ParseIntError};

pub fn decode_binary(s: &str) -> Result<Vec<u8>, ParseIntError> {
    (0..s.len())
        .step_by(9)
        .map(|i| u8::from_str_radix(&s[i..i + 8], 2))
        .collect()
}

fn main() -> Result<(), ParseIntError> {
    let binary: &str = "01100111 01101110 01101111 01110011 01110100 01110010";
    println!("{:}", String::from_utf8(decode_binary(binary)?).unwrap());
    //println!("{:?}", std::f64::NAN);
    //println!("{:?}", integer_decode(std::f64::NAN));
    //println!("{:?}", std::f64::INFINITY);
    //println!("{:?}", integer_decode(std::f64::INFINITY));
    //println!("{:?}", std::f64::NEG_INFINITY);
    //println!("{:?}", integer_decode(std::f64::NEG_INFINITY));
    //println!("pi = {:?}", pi());
    //println!("par_pi = {:?}", par_pi());
    //println!("par_pi() / pi() = {:?}", par_pi() / pi());
    //println!("pi() / par_pi() = {:?}", pi() / par_pi());
    Ok(())
}
