use billing_app::{MainMenu, Bills, get_input};
use billing_app::menu;


fn run() -> Option<()> {
      let mut bills = Bills::new();

            loop {
                  MainMenu::show();
                  let input = get_input()?;
                  match MainMenu::from_str(input.as_str()) {
                        Some(MainMenu::AddBill) => menu::add_bill(&mut bills),
                        Some(MainMenu::ViewBill) => menu::view_bill(&bills),
                        Some(MainMenu::RemoveBill) => menu::remove_bill(&mut bills),
                        Some(MainMenu::UpdateBill) => menu::update_bill(&mut bills),
                        None => break,
                  }
            }
      None
}

fn main() {
      run();
}