use std::env::args;
use std::fs;
use std::io::Result;
use std::path::Path;

fn main() -> Result<()> {
    // Collect the arguments
    let args: Vec<_> = args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <target>", args[0]);
        std::process::exit(1);
    }

    // Get the archive name
    let target_path = &args[1];

    // Get the path of the File with the given name
    let source_file = fs::File::open(target_path)?;

    //Read the zip file
    let mut zip_file = zip::ZipArchive::new(source_file)?;

    // Going through the collection by index & name in the zip file
    for i in 0..zip_file.len() {
        // println!("{}", zip_file.by_index(i)?.name());
        //Assigning each entry by index
        let mut entry = zip_file.by_index(i)?;
        //comparing each entry whether file or directory
        if entry.is_dir() {
            //creating directory by its entry name
            fs::create_dir_all(entry.name())?;
        } else {
            // create full path of the filename
            let out_path = Path::new(".").join(entry.name());

            // if filename has parent name
            if let Some(parent) = out_path.parent() {
                // create folder of the parent name
                fs::create_dir_all(parent)?;
                //create file
                let mut file = fs::File::create(&out_path)?;
                std::io::copy(&mut entry, &mut file)?;
                println!("Extracted: {}", entry.name());
            }
        }
    }
    Ok(())
}
