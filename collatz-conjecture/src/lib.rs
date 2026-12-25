pub fn collatz(n: u64) -> Option<u64> {
    if n == 0 {
        return Option::None;
    }

    let mut cpy = n;
    let mut stps = 0;
    while cpy > 1 {
        if cpy % 2 == 0 {
            cpy /= 2;
            stps += 1;
        } else {
            cpy = (3 * cpy + 1) / 2;
            stps += 2;
        }
    }
    return Option::Some(stps);
}
