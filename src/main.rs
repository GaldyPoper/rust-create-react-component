mod functions;
mod templates;

use functions::create_component_files;
use std::env;

fn parse_args() -> Result<(String, Option<String>), &'static str> {
    let mut args = env::args().skip(1);
    let component = args.next().ok_or("Missing component name")?;
    let directory = args.next();
    Ok((component, directory))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (component, directory) = parse_args()?;
    create_component_files(&component, directory)?;
    Ok(())
}
