extends Control

onready var icon = $Icon
onready var title_label = $TitleLabel
onready var sub_label = $SubLabel


func setup(item):
	title_label.text = str(item.get("title", ""))
	sub_label.text = str(item.get("subtitle", ""))
	icon.icon_kind = str(item.get("icon", "generic"))
	if item.has("color"):
		icon.icon_color = item.get("color")
