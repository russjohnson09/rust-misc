use std::{fs, path::Path};

fn read_trimmed(path: &Path) -> String {
    fs::read_to_string(path)
        .map(|value| value.trim().to_string())
        .unwrap_or_else(|_| "unknown".to_string())
}

fn main() -> std::io::Result<()> {
    let devices = Path::new("/sys/class/block");
    let mut found = false;

    for entry in fs::read_dir(devices)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();

        // Linux typically names optical drives sr0, sr1, and so on.
        if !name.starts_with("sr") {
            continue;
        }

        let device = entry.path().join("device");

        println!("Device: /dev/{name}");
        println!("  Vendor:  {}", read_trimmed(&device.join("vendor")));
        println!("  Model:   {}", read_trimmed(&device.join("model")));
        println!("  Revision: {}", read_trimmed(&device.join("rev")));
        found = true;
    }

    if !found {
        println!("No optical drives found.");
    }

    Ok(())
}