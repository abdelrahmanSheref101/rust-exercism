pub fn is_armstrong_number(num: u32) -> bool {
    let str_num = num.to_string();
    let count = str_num.len();
    let mut sum = 0;
    for digit in str_num.chars() {
        sum += digit.to_digit(10).unwrap().pow(count as u32);
    }
    sum == num
}
