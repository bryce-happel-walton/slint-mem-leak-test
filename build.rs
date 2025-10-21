use std::path::Path;

const SLINT_PATH: &str = "src/slint"; // path to the directory that contains `main.slint`

fn main() {
    let slint_path = Path::new(SLINT_PATH);
    slint_build::compile(slint_path.join("main.slint")).unwrap();
}
