pub fn build_proverb(list: &[&str]) -> String {
    let mut output = String::new();
    //i , i+1
    if list.is_empty() {
        return output;
    }

    for pair in list.windows(2) {
        output.push_str(&format!(
            "For want of a {} the {} was lost.\n",
            pair[0], pair[1]
        ));
    }
    output.push_str(&format!("And all for the want of a {}.", list[0]));

    output
}
