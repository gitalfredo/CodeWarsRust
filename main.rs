mod kyu7;
mod kyu6;
mod kyu3;

use kyu7::k7_sum_digits::sum_digits;
use kyu7::k7_is_triangle::is_triangle;
use kyu7::k7_xos::xos;
use kyu7::k7_maskify::maskify;
use kyu7::k7_disemvowel_trolls::disemvowel;

use kyu6::k6_romantointeger::roman_to_integer;
use crate::kyu6::k6_romantointeger::NumeralValues;

use kyu3::k3_fast_fib::fib;
use num::{Zero, One, bigint::BigInt};
use std::str::FromStr;


struct TriangleTuple(i32,i32,i32);

fn dotest(n: i32, expected: BigInt) {
    let actual = fib(n);
    assert!(actual == expected,
        "Test failed with n = {n}\nExpected \"{expected:?}\"\nBut got \"{actual:?}\"")
}


// If you use `main()`, declare it as `pub` to see it in the output:
pub fn main() { 
    let s = String::from("The30quick20brown10f0x1203jumps914ov3r1349the102l4zy");
    let adding: u32 = sum_digits(s);    

    assert_eq!(adding, 53, "Failed to match value (53)");

    // Testing checking if is triangle
    let a = 3;
    let b = 4;
    let c = 5;
    let t = TriangleTuple(a,b,c);
    let triangle = is_triangle(t);
    assert_eq!(triangle, true, "Failed to check that it is a triangle");
    
    // xos (strings of xoxoxxx return true if amount of x,o match)
    let s = "xooxxxoxoooooooxxxxx";  // true
    let x0 = xos(s);
    assert_eq!(x0, true, "Failed to check that {s} has the same amount of x and o");

    let s = "xooX";  // true
    let x0 = xos(s);
    assert_eq!(x0, true, "Failed to check that {s} has the same amount of x and o");

    // 6 kyu: romans to integer
    let mut s = "XIX";  // 19
    let table = NumeralValues::new();
    let conversion = roman_to_integer(s,&table);
    assert_eq!(conversion, 19, "Failed to convert {s} to integer 19 (actual: {conversion})");

    s = "XCV";  // 95
    let conversion = roman_to_integer(s,&table);
    assert_eq!(conversion, 95, "Failed to convert {s} to integer 95 (actual: {conversion})");

    // 7 kyu: maskify
    assert_eq!(maskify("4556364607935616"), "############5616");
    assert_eq!(maskify("1"), "1");
    assert_eq!(maskify("11111"), "#1111");

    // 7: Trolls
    assert_eq!(disemvowel("aeiouAEIOU"), "");
    assert_eq!(disemvowel("LOL"), "LL");
    assert_eq!(disemvowel("Trolls live in the forest!"), "Trlls lv n th frst!");


    // 3: fast fib
    dotest(0, BigInt::zero());
    dotest(1, BigInt::one());
    dotest(2, BigInt::one());
    dotest(3, BigInt::from(2));
    dotest(4, BigInt::from(3));
    dotest(5, BigInt::from(5));
    
    dotest(-1, BigInt::from(1));
    dotest(-6, BigInt::from(-8));
    dotest(-96, BigInt::from_str("-51680708854858323072").unwrap());
    
    dotest(
        -500,
        BigInt::from_str("-139423224561697880139724382870407283950070256587697307264108962948325571622863290691557658876222521294125")
        .unwrap()
    );
    dotest(
        1000,
        BigInt::from_str("43466557686937456435688527675040625802564660517371780402481729089536555417949051890403879840079255169295922593080322634775209689623239873322471161642996440906533187938298969649928516003704476137795166849228875")
        .unwrap()
    );

    let n = fib(2_000_000);
    println!("n size is {}",n.to_string().len());
}
