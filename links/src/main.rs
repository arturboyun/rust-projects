fn main() {
    let mut s1 = String::from("Class: ");

    let len = calculate_length(&s1);

    println!("Len: {len}");
    append_warrior(&mut s1);
    println!("{}", s1);
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn append_warrior(s: &mut String) {
    s.push_str("Warrior")
}
