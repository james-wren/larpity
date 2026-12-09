use std::sync::{LazyLock, Mutex};

#[derive(Clone)]
pub struct SettOptions {
    pub name: String,
    pub options: Vec<String>,
    pub selected: usize,
}

pub static SETTINGS: LazyLock<Mutex<Vec<SettOptions>>> = 
LazyLock::new(|| {
    Mutex::new(vec![
        SettOptions {
            name: String::from("Color Theme"),
            options: [
                String::from("Original"),
                String::from("Moss"),
                String::from("Slime Mold"),
                String::from("Lava"),
                String::from("Water")
            ].to_vec(),
            selected: 0,
        },
        SettOptions {
            name: String::from("Seed"),
            options: (0..=1000).map(|n| n.to_string()).collect(),
            selected: 0
        }
    ])
});