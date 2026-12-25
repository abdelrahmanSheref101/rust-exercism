//improved using logic operators
pub fn is_leap_year(year: u64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn is_leap_year_v1(year: u64) -> bool {
    let rem = year % 4;
    if rem == 0 {
        if year % 400 == 0 {
            return true;
        } else if year % 100 == 0 {
            return false;
        } else {
            return true;
        }
    } else {
        return false;
    }
}
