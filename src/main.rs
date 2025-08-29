use serde::{Deserialize, Serialize};

//Alltid default
fn always_unknown() -> String {
    "unknown".to_string()
}

#[derive(Serialize, Deserialize, Debug)]
//#[serde(rename_all = "camelCase")] ignorer denne nå
struct Animal {
    #[serde(rename = "type")] //Unngå kræsj med rust sine nøkkelord
    animal_type: String,
    name: String,
    is_alive: bool,
    #[serde(default)]
    age: u8, //default == 0 & finnes ikke i struct
    #[serde(default = "always_unknown")]
    species: String,
}

fn main() {
    //json verdiene som er "satt" og skal leses av rust
    let data = r#"{
        "type": "Dog",
        "name": "Tom",
        "isAlive": true
    }"#;

    //Deserialization
    let a: Animal = serde_json::from_str(data).unwrap();

    //Serialization
    let json = serde_json::to_string(&a).unwrap();

    println!("{:?}", a); //kjører json 
    //println!("{}", json); //kjører rust
}
