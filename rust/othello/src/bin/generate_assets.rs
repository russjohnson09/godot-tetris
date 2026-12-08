#[path = "../asset_gen.rs"]
mod asset_gen;

fn main() {
    asset_gen::generate_assets();
    println!("Assets generated successfully!");
}
