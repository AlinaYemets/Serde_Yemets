use serde::{Serialize, Deserialize};
use serde_json;

#[derive(Serialize, Deserialize, Debug)]
pub struct User {
    name: String,
    email: String,
    birthdate: String,
}

pub fn run() {
    let user = User {
        name: "Іван".to_string(),
        email: "ivan@example.com".to_string(),
        birthdate: "2000-01-01".to_string(),
    };

    let json = serde_json::to_string(&user).expect("Помилка серіалізації");
    println!("Серіалізований JSON: {}", json);

    let deserialized_user: User = serde_json::from_str(&json).expect("Помилка десеріалізації");
    println!("Десеріалізований користувач: {:?}", deserialized_user);
}
