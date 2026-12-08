- [ ] The Game over screen should be overlayed on top of the board at the end of the game. It should be in a somewhat transparent box so that the board remains visible.
- [ ] src/bin/generate_video.rs is using too much copy / paste code. It should be using the same code shared with main.rs for rendering. The frames captured also do not include the UI text when they should.
- [ ] Refactor main.rs to keep code complexity down. Use unit tests whenever helpful to reduce risk of regression.
- [ ] The game over screen is a little hard to see a grey semi-transparent box should be added to it. The text itself should also be white with a black outline to make it more legible.
- [ ] Add a unit test included in cargo test that will output the game over screen in assets/
- [ ] Refactor `main.rs` to call `render_shared::draw_grid_lines()` / `render_shared::draw_pieces()` (or unify via a trait / canvas abstraction).


alias godot='/c/Godot_v4.7.2-stable_win64/Godot_v4.7.2-stable_win64.exe'

echo "alias godot='/c/Godot_v4.7.2-stable_win64/Godot_v4.7.2-stable_win64.exe'" >> ~/.bashrc
source ~/.bashrc
godot --version



C:\Godot_v4.7.2-stable_win64\Godot_v4.7.2-stable_win64.exe