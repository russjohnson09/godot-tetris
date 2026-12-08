#[path = "../asset_gen.rs"]
mod asset_gen;

fn main() {
    asset_gen::generate_sounds();
    println!("Sound assets generated successfully!");
}
