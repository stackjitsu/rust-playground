use std::collections::HashMap;

fn main() {
    let mut hshmap = HashMap::new();
    hshmap.insert(String::from("ronaldo"), 7);

    let value = hshmap.get("ronaldo").copied().unwrap_or(0);
    hshmap.entry(String::from("ronaldo").or_insert(10));

    println!("{}", value);
}
