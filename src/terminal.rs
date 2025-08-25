pub fn read_input() -> Option<String> {
    let mut s = String::new();
    match std::io::stdin().read_line(&mut s) {
        Ok(_) => Some(s),
        Err(_) => None,
    }
}

pub fn write_output(msg: &str) {
    println!("{}", msg);
}
