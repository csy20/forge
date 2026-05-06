use crate::templates;
use std::error::Error;

pub fn handle_list() -> Result<(), Box<dyn Error>> {
    println!("Available templates:");
    println!();

    for name in templates::get_template_names() {
        let desc = templates::get_template_description(name);
        println!("  {:16} - {}", name, desc);
    }

    Ok(())
}
