pub fn gcd(mut m: u64, mut n: u64) -> u64 {

    while n != 0{
        let remainder = m % n;
        m = n;
        n = remainder;
    }

    m
}



#[test]
fn test_gcd() {
    assert_eq!(gcd(14, 15), 1);
    assert_eq!(gcd(2 * 3 * 5 * 11 * 17,
    3 * 7 * 11 * 13 * 19),
    3 * 11);
}