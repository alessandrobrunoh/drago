fn main() {
    // New migrations must enter the program even if no code changes.
    println!("cargo:rerun-if-changed=migrations");
}
