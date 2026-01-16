fn main() {
    let mut text = String::from("Rust");

    modify_text(&mut text);

    println!("Final text: {}", text);
}

fn modify_text(t: &mut String) {
    t.push_str(" is safe!");
}
