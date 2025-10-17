use std::fs::{ create_dir, write};
use std::path::PathBuf;

use crate::templates::{component_template, unit_test_template};

fn get_current_dir() -> std::io::Result<PathBuf> {
    Ok(std::env::current_dir()?)
}

fn get_subdir_path(subdir_name: &str) -> std::io::Result<PathBuf> {
    Ok(get_current_dir()?.join(subdir_name))
}

fn create_subdir(subdir_name: &str) -> std::io::Result<()> {
    create_dir(get_subdir_path(subdir_name)?)
}

fn create_file(subdir_name: &str, file_name: &str, template: &str) -> std::io::Result<()> {
    write(get_subdir_path(subdir_name)?.join(file_name), template)
}

pub fn create_component_files(component_name: &str) -> std::io::Result<()> {
    create_subdir(component_name)?;
    [(format!("{}.tsx", component_name), component_template(component_name)),
     (format!("{}.unit.spec.tsx", component_name), unit_test_template(component_name))]
        .iter()
        .try_for_each(|(filename, content)| create_file(component_name, filename, content))?;
    Ok(())
}