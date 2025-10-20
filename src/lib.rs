use std::io;

pub mod menu;


#[derive(Debug, Clone)]
pub struct Bill {
      name: String,
      amount: f64,
}

pub struct Bills {
      val: Vec<Bill>,
}

impl Bills {
      pub fn new() -> Self {
            Self { val: vec![] }
      }

      fn add(&mut self, bill: Bill) {
            self.val.push(bill);
      }

      fn get_all(&self) -> Vec<&Bill> {
            self.val.iter().collect()
      }
}

pub fn get_input() -> Option<String> {
      let mut buffer = String::new();
      
      while io::stdin().read_line(&mut buffer).is_err() {
              println!("Error reading input. Please try again:");
              buffer.clear();
      }

      let input = buffer.trim().to_owned();
      if &input == "" { // or input.is_empty()
            None
      }
      else {
            Some(input)
      }

}

fn get_bill_amounts() -> Option<f64> {
      println!("Amount: ");
      loop {
            let input = match get_input() {
                  Some(input) => input,
                  None => return None,
            };

            if &input == "" {
                  return None;
            }

            let parsed_input: Result<f64, _> = input.parse();
            match parsed_input {
                  Ok(amount) => return Some(amount),
                  Err(_) => {
                        println!("Invalid amount. Please enter a valid number:");
                  }
            }

      }
}

pub enum MainMenu {
      AddBill,
      ViewBill,
}


impl MainMenu {
      pub fn from_str(input: &str) -> Option<MainMenu> {
            match input {
                  "1" => Some(Self::AddBill),
                  "2" => Some(Self::ViewBill),
                  _ => None,
            }
      }

      pub fn show() {
            println!("");
            println!(" == Bill Manager ==");
            println!("1. Add Bill");
            println!("2. View Bill");
            println!("");
            println!("Please enter your choice: ");
      }
}


