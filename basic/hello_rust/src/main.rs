use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Simple {
    message: Vec<String>
}

fn main() {
    let simple = Simple {
        message: vec![String::from("Hello"), String::from("World")],
    };

    let x = serde_json::to_string(&simple).unwrap();

    println!("Serialized: {}", x);
}
