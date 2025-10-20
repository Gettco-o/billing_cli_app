use billing_app::{MainMenu, Bills, get_input};
use billing_app::menu;

fn main() {

      let mut bills = Bills::new();

      loop {
            MainMenu::show();
            let input = get_input().expect("No data entered");
            match MainMenu::from_str(input.as_str()) {
                  Some(MainMenu::AddBill) => menu::add_bill(&mut bills),
                  Some(MainMenu::ViewBill) => menu::view_bill(&bills),
                  Some(MainMenu::RemoveBill) => menu::remove_bills(&mut bills),
                  None => return,
            }
      }
}