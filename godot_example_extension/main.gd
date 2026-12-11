extends Node
## Minimal GDScript usage of the Rust `ExampleGreeter` node from the
## example_godot_extension GDExtension (see ../rust/example_godot_extension).
##
## Build the extension first, or Godot cannot find the `ExampleGreeter`
## type and this scene's child node becomes an invisible placeholder:
##   cargo build --manifest-path rust/example_godot_extension/Cargo.toml

func _ready() -> void:
	var greeter = $ExampleGreeter
	greeter.greeted.connect(_on_greeted)

	var message: String = greeter.greet("Godot")
	print(message)
	print("count: ", greeter.get_count())


func _on_greeted(count: int) -> void:
	print("signal greeted: count=", count)
