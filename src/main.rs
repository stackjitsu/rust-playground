use ::std::fs::*;
fn main() {
    let file = File::open("main.rs");

    let f = match file {
        Ok(File) => file,
        Err(error) => panic!("{:?}", error),
    };

    println!("Hello, world!");
}
