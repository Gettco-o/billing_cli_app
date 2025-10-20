use std::{collections::HashMap, io};

pub mod menu;


#[derive(Debug, Clone)]
pub struct Bill {
      name: String,
      amount: f64,
}

pub struct Bills {
      inner: HashMap<String, Bill>,
}

impl Bills {
      pub fn new() -> Self {
            Self { inner: HashMap::new() }
      }

      fn add(&mut self, bill: Bill) {
            self.inner.insert(bill.name.to_string(), bill);
      }

      fn get_all(&self) -> Vec<&Bill> {
            self.inner.values().collect()
      }

      fn remove(&mut self, name: &str) -> bool {
            self.inner.remove(name).is_some()  // Option<Bill>
      }

      fn update(&mut self, name: &str, amount: f64) -> bool {
            match self.inner.get_mut(name) {
                  Some(bill) => {
                        bill.amount = amount;
                        true
                  },
                  None => false,
            }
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
                        println!("Ininnerid amount. Please enter a innerid number:");
                  }
            }

      }
}

pub enum MainMenu {
      AddBill,
      ViewBill,
      RemoveBill,
      UpdateBill,
}


impl MainMenu {
      pub fn from_str(input: &str) -> Option<MainMenu> {
            match input {
                  "1" => Some(Self::AddBill),
                  "2" => Some(Self::ViewBill),
                  "3" => Some(Self::RemoveBill),
                  "4" => Some(Self::UpdateBill),
                  _ => None,
            }
      }

      pub fn show() {
            println!("");
            println!(" == Bill Manager ==");
            println!("1. Add Bill");
            println!("2. View Bill");
            println!("3. Remove Bill");
            println!("4. Update Bill");
            println!("");
            println!("Please enter your choice: ");
      }
}


