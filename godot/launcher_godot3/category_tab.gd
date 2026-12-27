extends Control

onready var icon = $Icon
onready var name_label = $NameLabel


func setup(category):
	name_label.text = str(category.get("name", ""))
	icon.icon_kind = str(category.get("icon", "generic"))
	icon.icon_color = category.get("color", Color(0.92, 0.94, 0.98, 1.0))
