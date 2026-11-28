use std::io;
use std::io::Read;


fn main(){
      println!("Welcome to the Globacom database! Please input your management status.");
let mut string1 = String::new();
    io::stdin().read_line(&mut string1).expect("not a valid string :-(");
println!("Alright! heres your information :")
 let choice = match string1.trim().to_lowercase().as_str(){
        "administrator" => admin(),
        "project manager" => pjmanager(),
        "employee" => emp(),
        "customer" => customer(),
        "vendor" => vendor(),
        _ => println!("invalid input"),
         };
return choice;

}
    fn emp(){
    let mut file = std::fs::File::open("staff_tb.sql").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    print!("{}", contents);
    }
    
    fn pjmanager(){
     let mut file = std::fs::File::open("project_db.sql").unwrap();
    let mut contents1 = String::new();
    file.read_to_string(&mut contents1).unwrap();
    print!("{}", contents1);
    }

    fn customer(){
     let mut file = std::fs::File::open("customer_db.sql").unwrap();
    let mut contents2 = String::new();
    file.read_to_string(&mut contents2).unwrap();
    print!("{}", contents2);
    }

    fn vendor(){
     let mut file = std::fs::File::open("dataplan_db.sql").unwrap();
    let mut contents3 = String::new();
    file.read_to_string(&mut contents3).unwrap();
    print!("{}", contents3);
    }

    fn admin(){
     let mut file = std::fs::File::open("globacom_dbase.sql").unwrap();
    let mut contents4 = String::new();
    file.read_to_string(&mut contents4).unwrap();
    print!("{}", contents4);
    }