use serde::{Deserialize, Serialize};

//default = path: unknown på species
fn always_unknown() -> String {
    "unknown".to_string()
}

//default - ligger heller ikke i json
fn default_place() -> String {
    "Norway".to_string()
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")] 
struct Animal {
    #[serde(rename = "type")] //Unngå kræsj med rust sine nøkkelord
    animal_type: String,
    name: String,
    is_alive: bool,
    #[serde(default)]
    age: u8, //default == 0 
    #[serde(default = "always_unknown")]
    species: String,
    wears_shoes: bool,
    #[serde(default = "default_place")]
    place_of_birth: String
}

fn main() {
    //json verdiene som er "satt" og skal leses av rust
    let data = r#"{
        "type": "Dog",
        "name": "Tom",
        "isAlive": true,
        "wearsShoes": false
    }"#;

    //Deserialization json --> rust
    let a: Animal = serde_json::from_str(data).unwrap();

    //Serialization rust --> json
    //let json = serde_json::to_string(&a).unwrap();

    println!("{:?}", a); //kjører json 
    //println!("{}", json); 
}
