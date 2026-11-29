
use num::bigint::BigInt;

fn fib_helper(n: i32) -> (BigInt, BigInt) {
    if n<0 {
    
        return ((-1 as i32).pow((-n as u32)+1)*fib_helper(-n).0,BigInt::from(0));
    }
    
    if n == 0 {
        return (BigInt::from(0), BigInt::from(1));
    }else if n == 1 {
        return (BigInt::from(1), BigInt::from(1));
    }

    let (a,b) = fib_helper(n/2);
    let c = &a*(2*&b - &a);
    let d = &a.pow(2) + &b.pow(2);
    if n % 2 == 0 {
        (c, d)
    }else {
        let e = &c + &d;
        (d, e)
    }
}

pub fn fib(n: i32) -> BigInt {
    fib_helper(n).0
}

