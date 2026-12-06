use query_wmi::{COMLibrary, computer_hardware::get_Win32_CDROMDrive};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let com = COMLibrary::new()?;
    let drives = get_Win32_CDROMDrive(com)?;

    for drive in drives {
        println!("{drive:#?}");
    }

    Ok(())
}