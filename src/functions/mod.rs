use std::fs::{create_dir_all, read_to_string, write};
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

    let parent_path = dir_path.parent().unwrap();
    let index_path = parent_path.join("index.ts");
    update_index_file(&index_path, component_name)?;

    Ok(())
}

fn update_index_file(index_path: &Path, component_name: &str) -> std::io::Result<()> {
    let export_line = format!("export * from './{component_name}/{component_name}';\n");

    if index_path.exists() {
        let mut lines: Vec<String> = read_to_string(index_path)?
            .lines()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect();

        if !lines.contains(&export_line.trim().to_string()) {
            lines.push(export_line.trim().to_string());
            lines.sort(); // alphabetic
        }

        let content = lines
            .into_iter()
            .map(|l| format!("{l}\n"))
            .collect::<String>();

        write(index_path, content)?;
        println!("Updated {}", index_path.display());
    } else {
        write(index_path, export_line)?;
        println!("Created {}", index_path.display());
    }

    Ok(())
}
