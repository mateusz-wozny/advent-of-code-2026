use std::{
    fs::{read_to_string, write, File},
    io,
    path::PathBuf,
};

use clap::Parser;
use std::fs::copy;

/// A simple program to create new files for solutions
#[derive(Parser, Debug)]
struct Args {
    /// The target filename
    #[clap(short, long)]
    target: String,

    /// The source (template) filename
    #[clap(short, long, default_value = "src/bin/NN.rs")]
    source: PathBuf,

    /// Inputs dir
    #[clap(short, long, default_value = "input")]
    inputs: PathBuf,
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    let dst = &args.source.with_file_name(format!("{}.rs", args.target));

    copy(args.source, dst)?;

    let content = read_to_string(dst)?; // open + read
    let edited = content.replace("NN", &args.target); // edit in memory
    write(dst, edited)?;

    println!("Prepared file {}", dst.display());
    for filename in [
        format!("{}p1.txt", args.target),
        format!("{}p2.txt", args.target),
    ] {
        let path = args.inputs.join(filename);
        File::create(&path)?;
        println!("Created input file {}", path.display());
    }

    Ok(())
}
