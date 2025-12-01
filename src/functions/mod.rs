use std::fs::{create_dir_all, write};
use std::path::{Path, PathBuf};

use crate::templates::{component_template, integration_test_template, unit_test_template};

pub fn create_component_files(component_name: &str, path: Option<String>) -> std::io::Result<()> {
    let dir_path: PathBuf = match path {
        Some(p) if !p.is_empty() => Path::new(&p).join(component_name),
        _ => PathBuf::from(component_name),
    };

    create_dir_all(&dir_path)?;

    let files = [
        (
            format!("{}.tsx", component_name),
            component_template(component_name),
        ),
        (
            format!("{}.unit.spec.tsx", component_name),
            unit_test_template(component_name),
        ),
        (
            format!("{}.integration.spec.tsx", component_name),
            integration_test_template(component_name),
        ),
    ];

    for (filename, content) in files {
        let file_path = dir_path.join(&filename);
        write(&file_path, content)?;
        println!("Created {}", file_path.display());
    }

    Ok(())
}
