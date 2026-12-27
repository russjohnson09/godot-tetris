#!/usr/bin/env python3
"""Convert godot/board_games (Godot 4) sources to Godot 3 (GDNative) style.

Mechanical transforms only; hand-review the output afterwards. Run from the
repository root:

    python3 scripts/convert_board_games_godot3.py

In-place edits files under godot/board_games_godot3/. Kept as a one-shot
tool; the converted tree is what gets committed.
"""

import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "godot", "board_games_godot3"))

# font family -> ttf (used by scene font override conversion)
FONT_FAMILIES = {
    "lato_regular": "res://assets/fonts/Lato-Regular.ttf",
    "lato_bold": "res://assets/fonts/Lato-Bold.ttf",
    "imfell": "res://assets/fonts/IM_Fell_English.ttf",
}
FONT_SIZES = [14, 15, 16, 18, 19, 20, 21, 22, 24, 26, 28, 30, 32, 34, 36, 40, 56, 64, 72]
DEFAULT_SIZE = 16

# GDNative class name -> gdnlib file (registered per *_godot3 port)
GDNATIVE_CLASSES = {
    "KlondikeCore": "klondike_godot3.gdnlib",
    "SpiderCore": "spider_godot3.gdnlib",
    "GolfCore": "golf_godot3.gdnlib",
    "TriPeaksCore": "tripeaks_godot3.gdnlib",
    "ChessCore": "chess_godot3.gdnlib",
    "CheckersCore": "checkers_godot3.gdnlib",
    "FirebaseAuth": "firebase_auth_godot3.gdnlib",
}

NODE_HEADER_RE = re.compile(r'^\[node name="([^"]+)"( type="([^"]+)")?(.*)\]$')
EXT_RESOURCE_RE = re.compile(r'^\[ext_resource (.*)\]$')
SUB_RESOURCE_RE = re.compile(r'^\[sub_resource type="([^"]+)" id="([^"]+)"(.*)\]$')
GD_SCENE_RE = re.compile(r'^\[gd_scene (.*)\]$')
CONNECTION_RE = re.compile(r'^\[connection (.*)\]$')


def ensure_fonts():
    os.makedirs(os.path.join(ROOT, "fonts"), exist_ok=True)
    for family, ttf in FONT_FAMILIES.items():
        for size in FONT_SIZES:
            path = os.path.join(ROOT, "fonts", f"{family}_{size}.tres")
            if os.path.exists(path):
                continue
            with open(path, "w") as fh:
                fh.write(
                    f'[gd_resource type="DynamicFont" load_steps=2 format=2]\n\n'
                    f'[ext_resource path="{ttf}" type="DynamicFontData" id=1]\n\n'
                    f"[resource]\n"
                    f"size = {size}\n"
                    f"font_data = ExtResource( 1 )\n"
                )


# ---------------------------------------------------------------------------
# GDScript transforms
# ---------------------------------------------------------------------------

def convert_gd(text):
    lines = text.split("\n")
    out = []
    i = 0
    while i < len(lines):
        line = lines[i]
        stripped = line.strip()

        if stripped == "@tool":
            indent = line[: len(line) - len(line.lstrip())]
            out.append(f"{indent}tool")
            i += 1
            continue

        if stripped.startswith("@export_group"):
            i += 1
            continue

        if stripped.startswith("@export_range"):
            new_line = line.replace("@export_range", "export_range", 1)
            setter_match = re.match(r"^(.*?)(:\s*)$", new_line)
            is_setter = setter_match is not None
            if is_setter:
                new_line = setter_match.group(1)
                vname = re.search(r"var\s+(\w+)", new_line)
                helper = f"_set_{vname.group(1)}" if vname else "_set_value"
                new_line = f"{new_line} setget {helper}"
            out.append(new_line)
            i += 1
            if i < len(lines) and re.match(r"^\s+set\(value\):\s*$", lines[i]):
                body = []
                i += 1
                while i < len(lines) and (lines[i].strip() == "" or lines[i].startswith("\t")):
                    body.append(lines[i])
                    i += 1
                if is_setter:
                    out.append(f"func {helper}(value):")
                    for bl in body:
                        if bl.startswith("\t"):
                            bl = bl[1:]
                        out.append(bl)
            continue

        if stripped.startswith("@export var") or stripped.startswith("@onready var"):
            new_line = line.replace("@export var", "export var", 1).replace(
                "@onready var", "onready var", 1
            )
            new_line = new_line.replace(": Texture2D", ": Texture")
            # setter-block declaration: "var x: T = v:" followed by a
            # "set(value):" block -> Godot 3 setget + helper method
            setter_match = re.match(r"^(.*?)(:\s*)$", new_line)
            is_setter = setter_match is not None
            if is_setter:
                new_line = setter_match.group(1)
                # pick a helper name from the var name
                vname = re.search(r"var\s+(\w+)", new_line)
                helper = f"_set_{vname.group(1)}" if vname else "_set_value"
                new_line = f"{new_line} setget {helper}"
            out.append(new_line)
            i += 1
            if i < len(lines) and re.match(r"^\s+set\(value\):\s*$", lines[i]):
                body = []
                i += 1
                while i < len(lines) and (lines[i].strip() == "" or lines[i].startswith("\t")):
                    body.append(lines[i])
                    i += 1
                if is_setter:
                    out.append(f"func {helper}(value):")
                    for bl in body:
                        # body was indented under "set(value):"; dedent one level
                        if bl.startswith("\t"):
                            bl = bl[1:]
                        out.append(bl)
            continue

        # obj.sig.connect(method) -> obj.connect("sig", self, "method")
        m = re.match(r"^(\s*)([\w.$]+)\.(\w+)\.connect\((\w+)\)\s*$", line)
        if m:
            indent, obj, sig, method = m.groups()
            if sig not in ("connect", "disconnect", "emit"):
                out.append(f'{indent}{obj}.connect("{sig}", self, "{method}")')
                i += 1
                continue

        out.append(line)
        i += 1
    text = "\n".join(out)

    # --- Godot 4 -> Godot 3 API renames (whole-file) ---
    text = text.replace("get_tree().change_scene_to_file(", "get_tree().change_scene_to(")
    text = re.sub(r"\bchange_scene_to_file\(", "change_scene_to(", text)
    # String/Array/Dictionary is_empty() -> empty()
    text = re.sub(r"\.is_empty\(\)", ".empty()", text)
    # InputEventKey.keycode -> scancode
    text = re.sub(r"\.keycode\b", ".scancode", text)
    # CanvasItem.queue_redraw() -> update()
    text = re.sub(r"queue_redraw\(\)", "update()", text)
    # Engine.is_editor_hint() -> Engine.editor_hint
    text = re.sub(r"Engine\.is_editor_hint\(\)", "Engine.editor_hint", text)
    # DisplayServer -> OS equivalents
    text = re.sub(r"DisplayServer\.window_set_size\(Vector2i\((\d+), (\d+)\)\)",
                  r"OS.window_size = Vector2(\1, \2)", text)
    text = re.sub(r"DisplayServer\.get_display_safe_area\(\)", "OS.get_window_safe_area()", text)
    text = re.sub(r"DisplayServer\.is_touchscreen_available\(\)",
                  "OS.has_touchscreen_ui_hint()", text)
    # clampf/maxf/minf -> clamp/max/min (Godot 3 uses clamp/max/min for floats)
    text = re.sub(r"clampf\(", "clamp(", text)
    text = re.sub(r"maxf\(", "max(", text)
    text = re.sub(r"minf\(", "min(", text)
    # Time -> OS (Time does not exist in Godot 3)
    text = re.sub(r"Time\.get_ticks_msec\(\)", "OS.get_ticks_msec()", text)
    # Control.custom_minimum_size -> rect_min_size
    text = re.sub(r"custom_minimum_size", "rect_min_size", text)
    return text


# ---------------------------------------------------------------------------
# Scene transforms
# ---------------------------------------------------------------------------

def renumber_refs(text, ext_ids, sub_ids):
    """Rewrite ExtResource("x") / SubResource("x") references to numeric form."""

    def ext_ref(match):
        old = match.group(1)
        if old in ext_ids:
            return f"ExtResource( {ext_ids[old]} )"
        return match.group(0)

    def sub_ref(match):
        old = match.group(1)
        if old in sub_ids:
            return f"SubResource( {sub_ids[old]} )"
        return match.group(0)

    text = re.sub(r'ExtResource\("([^"]+)"\)', ext_ref, text)
    text = re.sub(r'SubResource\("([^"]+)"\)', sub_ref, text)
    return text


def convert_tscn(text):
    lines = text.split("\n")

    ext_ids = {}  # old string id -> new numeric id
    sub_ids = {}
    next_ext = 1
    next_sub = 1
    imfell_ext_ids = set()

    # Pass 1: assign numeric ids (skip FontFile ext_resources - they are
    # replaced by DynamicFont tres).
    font_ext_resource_ids = set()
    for line in lines:
        m = EXT_RESOURCE_RE.match(line.strip())
        if m:
            idm = re.search(r'\bid="([^"]+)"', m.group(1))
            if 'type="FontFile"' in m.group(1):
                if idm:
                    font_ext_resource_ids.add(idm.group(1))
                    if "IM_Fell_English.ttf" in m.group(1):
                        imfell_ext_ids.add(idm.group(1))
                continue
            if idm:
                ext_ids[idm.group(1)] = next_ext
                next_ext += 1
                if "IM_Fell_English.ttf" in m.group(1):
                    imfell_ext_ids.add(idm.group(1))
            continue
        m = SUB_RESOURCE_RE.match(line.strip())
        if m:
            sid = m.group(2)
            sub_ids[sid] = next_sub
            next_sub += 1

    font_ext_id = next_ext  # ids for the DynamicFont tres we add
    used_fonts = []  # (family, size)

    def add_font(family, size):
        for idx, (f2, s2) in enumerate(used_fonts):
            if f2 == family and s2 == size:
                return font_ext_id + idx
        used_fonts.append((family, size))
        return font_ext_id + len(used_fonts) - 1

    gdnative_nodes = []  # (node name, class name) needing NativeScript wiring

    out = []
    i = 0
    node_family = "lato_regular"
    node_size = None
    pending_font_override = None  # (family) seen from theme_override_fonts/font

    while i < len(lines):
        line = lines[i]
        stripped = line.strip()

        m = GD_SCENE_RE.match(stripped)
        if m:
            attrs = m.group(1)
            attrs = re.sub(r'\bformat=3\b', "format=2", attrs)
            attrs = re.sub(r'\buid="[^"]*"\s*', "", attrs)
            attrs = attrs.strip()
            out.append(f"[gd_scene {attrs}]")
            i += 1
            continue

        m = EXT_RESOURCE_RE.match(stripped)
        if m:
            attrs = m.group(1)
            idm = re.search(r'\bid="([^"]+)"', attrs)
            if idm and idm.group(1) in font_ext_resource_ids:
                i += 1  # drop FontFile ext_resource (replaced by DynamicFont)
                continue
            attrs = re.sub(r'\buid="[^"]*"\s*', "", attrs)
            attrs = attrs.replace('type="Texture2D"', 'type="Texture"')
            if idm and idm.group(1) in ext_ids:
                attrs = re.sub(r'\bid="[^"]+"', f"id={ext_ids[idm.group(1)]}", attrs, count=1)
            out.append(f"[ext_resource {attrs}]")
            i += 1
            continue

        m = SUB_RESOURCE_RE.match(stripped)
        if m:
            stype, sid, rest = m.groups()
            out.append(f'[sub_resource type="{stype}" id={sub_ids[sid]}{rest}]')
            i += 1
            continue

        m = NODE_HEADER_RE.match(stripped)
        if m:
            name, _typem, ntype, rest = m.groups()
            # flush pending font override for previous node (font without size)
            if pending_font_override is not None and node_size is None:
                family = pending_font_override
                fid = add_font(family, DEFAULT_SIZE)
                out.append(f"custom_fonts/font = ExtResource( {fid} )")
            node_family = "lato_regular"
            node_size = None
            pending_font_override = None

            # strip Godot 4 unique_id from node headers
            rest = re.sub(r"\s+unique_id=\d+", "", rest)
            if ntype in GDNATIVE_CLASSES:
                gdnative_nodes.append((name, ntype))
                out.append(f'[node name="{name}" type="Node"{rest}]')
                i += 1
                continue
            if ntype and "Button" in ntype:
                node_family = "lato_bold"
            if ntype:
                out.append(f'[node name="{name}" type="{ntype}"{rest}]')
            else:
                out.append(f'[node name="{name}"{rest}]')
            i += 1
            continue

        if CONNECTION_RE.match(stripped):
            out.append(line)
            i += 1
            continue

        # Attribute lines inside a node
        if "=" in stripped and not stripped.startswith("["):
            key = stripped.split("=", 1)[0].strip()
            if key in ("layout_mode", "anchors_preset", "unique_id",
                       "grow_horizontal", "grow_vertical"):
                i += 1
                continue
            if key in ("offset_left", "offset_right", "offset_top", "offset_bottom"):
                out.append(line.replace(key, key.replace("offset", "margin"), 1))
                i += 1
                continue
            if key == "custom_minimum_size":
                out.append(line.replace("custom_minimum_size", "rect_min_size", 1))
                i += 1
                continue
            if key == "expand_mode":
                indent = line[: len(line) - len(line.lstrip())]
                out.append(f"{indent}expand = true")
                i += 1
                continue
            if key == "stretch_mode":
                m2 = re.search(r"stretch_mode = (\d+)", stripped)
                if m2:
                    v = int(m2.group(1))
                    v3 = v + 1  # Godot 3 enum has SCALE_ON_EXPAND at 0
                    out.append(line.replace(f"stretch_mode = {v}", f"stretch_mode = {v3}", 1))
                i += 1
                continue
            if key == "theme_override_font_sizes/font_size":
                m2 = re.search(r"= (\d+)\s*$", stripped)
                node_size = int(m2.group(1)) if m2 else DEFAULT_SIZE
                family = pending_font_override or node_family
                fid = add_font(family, node_size)
                indent = line[: len(line) - len(line.lstrip())]
                out.append(f"{indent}custom_fonts/font = ExtResource( {fid} )")
                pending_font_override = None
                i += 1
                continue
            if key == "theme_override_fonts/font":
                m2 = re.search(r'ExtResource\("([^"]+)"\)', stripped)
                old_id = m2.group(1) if m2 else ""
                pending_font_override = "imfell" if old_id in imfell_ext_ids else node_family
                i += 1
                continue
            if key == "theme_override_colors/font_color":
                out.append(line.replace("theme_override_colors/font_color",
                                        "custom_colors/font_color", 1))
                i += 1
                continue
            if key.startswith("theme_override_constants/"):
                out.append(line.replace("theme_override_constants",
                                        "custom_constants", 1))
                i += 1
                continue
            if key.startswith("theme_override_styles/"):
                out.append(line.replace("theme_override_styles",
                                        "custom_styles", 1))
                i += 1
                continue
            if key == "horizontal_alignment":
                out.append(line.replace("horizontal_alignment", "align", 1))
                i += 1
                continue
            if key == "vertical_alignment":
                out.append(line.replace("vertical_alignment", "valign", 1))
                i += 1
                continue
            if key == "autowrap_mode":
                indent = line[: len(line) - len(line.lstrip())]
                out.append(f"{indent}autowrap = true")
                i += 1
                continue

        out.append(line)
        i += 1

    # flush trailing pending font override
    if pending_font_override is not None and node_size is None:
        family = pending_font_override
        fid = add_font(family, DEFAULT_SIZE)
        out.append(f"custom_fonts/font = ExtResource( {fid} )")

    result = "\n".join(out)

    # Renumber ExtResource/SubResource references.
    result = renumber_refs(result, ext_ids, sub_ids)

    # Insert font ext_resources after the existing ext_resource block (or
    # after the [gd_scene] header when the scene has no ext_resources yet).
    if used_fonts:
        lines2 = result.split("\n")
        insert_at = 0
        for idx, l in enumerate(lines2):
            if l.startswith("[gd_scene "):
                insert_at = idx + 1  # default: right after the header
        for idx, l in enumerate(lines2):
            if l.startswith("[ext_resource "):
                insert_at = idx + 1
        font_lines = []
        for idx, (family, size) in enumerate(used_fonts):
            fid = font_ext_id + idx
            tres = f"res://fonts/{family}_{size}.tres"
            font_lines.append(f'[ext_resource path="{tres}" type="DynamicFont" id={fid}]')
        for offset, fl in enumerate(font_lines):
            lines2.insert(insert_at + offset, fl)
        result = "\n".join(lines2)

    # Wire GDNative nodes: add gdnlib ext_resource + NativeScript sub_resource,
    # and set script = SubResource(...) on the node.
    if gdnative_nodes:
        lines2 = result.split("\n")
        # gdnlib ext_resources get ids after font ext_resources
        gid_base = font_ext_id + len(used_fonts)
        added = []
        for idx, (name, cls) in enumerate(gdnative_nodes):
            gdnlib = GDNATIVE_CLASSES[cls]
            gid = gid_base + idx
            sid = next_sub + idx
            added.append((name, cls, gdnlib, gid, sid))
        # insert ext_resources after existing ext_resource block
        insert_at = 0
        for idx, l in enumerate(lines2):
            if l.startswith("[ext_resource "):
                insert_at = idx + 1
        for idx, (name, cls, gdnlib, gid, sid) in enumerate(added):
            lines2.insert(insert_at + idx,
                          f'[ext_resource path="res://{gdnlib}" type="GDNativeLibrary" id={gid}]')
        # insert sub_resources after the last ext_resource (before first node)
        sub_insert_at = 0
        for idx, l in enumerate(lines2):
            if l.startswith("[ext_resource "):
                sub_insert_at = idx + 1
        for idx, (name, cls, gdnlib, gid, sid) in enumerate(added):
            block = [
                f'[sub_resource type="NativeScript" id={sid}]',
                f'resource_name = "{cls}"',
                f'class_name = "{cls}"',
                f"library = ExtResource( {gid} )",
            ]
            for off, bl in enumerate(block):
                lines2.insert(sub_insert_at + idx * 5 + off, bl)
        # set script on the gdnative nodes
        for name, cls, gdnlib, gid, sid in added:
            for idx, l in enumerate(lines2):
                if l.startswith(f'[node name="{name}" type="Node"'):
                    lines2.insert(idx + 1, f"script = SubResource( {sid} )")
                    break
        result = "\n".join(lines2)

    return result


def main():
    if not os.path.isdir(ROOT):
        print(f"missing {ROOT}")
        return 1
    ensure_fonts()
    changed = 0
    for dirpath, _dirs, files in os.walk(ROOT):
        for name in files:
            if not (name.endswith(".gd") or name.endswith(".tscn")):
                continue
            path = os.path.join(dirpath, name)
            with open(path, "r", encoding="utf-8") as fh:
                text = fh.read()
            if name.endswith(".gd"):
                new = convert_gd(text)
            else:
                new = convert_tscn(text)
            if new != text:
                with open(path, "w", encoding="utf-8") as fh:
                    fh.write(new)
                changed += 1
    print(f"converted {changed} files under {ROOT}")
    return 0


if __name__ == "__main__":
    sys.exit(main())