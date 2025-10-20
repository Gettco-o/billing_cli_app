use crate::{Bill, Bills, get_input, get_bill_amounts};

pub fn add_bill(bills: &mut Bills) {
      println!("Bill name: ");

      let name = match get_input() {
            Some(name) => name,
            None => return,
      };

      let amount = match get_bill_amounts() {
            Some(amount) => amount,
            None => return,
      };

      let bill = Bill {name, amount};
      bills.add(bill);
      println!("Bill added successfully!");
}

pub fn view_bill(bills: &Bills) {
      for bill in bills.get_all() {
            println!("{:?}", bill);
      }

}

pub fn remove_bill(bills: &mut Bills) {
      for bill in bills.get_all() {
            println!("{:?}", bill);
      }

      println!("Enter the name of the bill to remove: ");
      let name = match get_input() {
            Some(name) => name,
            None => return,
      };

      if bills.remove(&name) {
            println!("Bill '{}' removed successfully!", name);
      } else {
            println!("Bill '{}' not found.", name);
      }
}

pub fn update_bill(bills: &mut Bills) {
      for bill in bills.get_all() {
            println!("{:?}", bill);
      }

      println!("Enter bill to update: ");

      let name = match get_input() {
            Some(name) => name,
            None => return,
      };
      
      let amount = match get_bill_amounts() {
            Some(amount) => amount,
            None => return,
      };

      if bills.update(&name, amount) {
            println!("Bill '{}' updated successfully!", name);
      } else {
            println!("Bill '{}' not found.", name);
      }
}

