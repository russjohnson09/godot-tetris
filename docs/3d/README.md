# 3D models and file formats

This directory contains 3D assets and their editable source files. Different 3D formats serve different purposes: mechanical CAD, 3D printing, artistic modeling, animation, and game-engine import.

## What is OpenSCAD?

[OpenSCAD](https://openscad.org/) is a free, open-source program for creating solid 3D CAD models from code. Its models are text files with the `.scad` extension.

OpenSCAD is different from Blender and most other modeling tools:

- You write code instead of manually sculpting or dragging vertices.
- Models are usually built with constructive solid geometry: adding, subtracting, and intersecting simple solids.
- Dimensions are stored as variables, making designs parametric and easy to adjust.
- It is especially useful for mechanical parts, brackets, cases, enclosures, adapters, and other precise printable objects.
- It is not normally used for characters, organic shapes, sculpted meshes, or animated game assets.

A simple OpenSCAD model may use:

- `cube()` for rectangular solids
- `cylinder()` and `sphere()` for curved solids
- `translate()` and `rotate()` to position geometry
- `union()` to combine shapes
- `difference()` to cut cavities, holes, and slots
- `intersection()` to keep only overlapping geometry

Because dimensions are variables, changing a value such as `wall = 2.4` updates the complete model when it is rendered.

## Using the OpenSCAD breadboard tray

`breadboard_idc_tray.scad` is the authoritative source for the breadboard tray. The generated STL is only a build output.

1. Install OpenSCAD from <https://openscad.org/downloads.html> or your operating system's package manager.
2. Open `breadboard_idc_tray.scad` in OpenSCAD.
3. Press **F5** for a fast preview.
4. Edit the variables near the top of the file as needed.
5. Press **F6** for a full render.
6. Use **File → Export → Export as STL** to create a printable mesh.

The STL can also be generated from the command line:

```sh
openscad -o breadboard_idc_tray.stl breadboard_idc_tray.scad
```

STL files are treated as generated output in this repository and are ignored by git. Keep and edit the `.scad` source; regenerate the `.stl` when needed.

## Breadboard IDC tray parameters

`breadboard_idc_tray.scad` is a simple open-top tray for a standard full-size solderless breadboard. It includes a centered top-entry notch for a 40-conductor IDC ribbon cable.

Important parameters:

- `inner_len`, `inner_width`, `board_height` — breadboard cavity dimensions
- `wall` — outer wall thickness
- `floor` — bottom thickness
- `ribbon_slot_width` — ribbon notch width
- `ribbon_slot_depth` — how far the notch extends downward from the top edge

## Common 3D model formats

| Format | Typical use | Notes |
| --- | --- | --- |
| `.scad` | OpenSCAD source | Parametric CAD source for mechanical or printable parts. Preferred editable format for the breadboard tray. |
| `.stl` | 3D printing | Triangulated mesh with geometry only. Usually no color, materials, UVs, scene hierarchy, or animation. Common slicer input. |
| `.3mf` | 3D printing | Newer printing format that can include units, colors, materials, print settings, and multiple objects. Generally more capable than STL for printing. |
| `.blend` | Blender source | Native editable Blender project. Can contain meshes, modifiers, materials, rigs, animations, cameras, lights, and scene settings. |
| `.glb` | Game engines and web 3D | Binary glTF 2.0 file. Recommended Godot interchange format for most Blender-created 3D assets because it is compact and self-contained. |
| `.gltf` | Game engines and web 3D | Text glTF 2.0 scene description, often accompanied by `.bin` and texture files. Useful when a text-based format is desirable, but it is less convenient to move around than `.glb`. |
| `.fbx` | DCC/game asset interchange | Common proprietary format for meshes, rigs, materials, and animation. Godot can import it, but glTF/GLB is generally preferred for this project. |
| `.obj` | Simple static meshes | Simple and widely supported, but limited. Does not properly represent modern materials, scene hierarchy, skeletal animation, or many other game-asset features. |
| `.mtl` | OBJ material companion | Accompanies some `.obj` files and describes basic materials and texture references. |
| `.dae` | COLLADA interchange | Older XML-based 3D scene format. Supported by Godot, but generally superseded by glTF. |
| `.step` / `.stp` | Mechanical CAD interchange | Precise CAD exchange format used by mechanical CAD tools. Useful for manufactured parts, but not a normal Godot asset format. |

## Blender versus OpenSCAD

Blender and OpenSCAD solve different modeling problems:

- Use **OpenSCAD** when exact dimensions matter and a part should be controlled by numeric parameters, such as an enclosure, bracket, spacer, or mounting plate.
- Use **Blender** when the model needs sculpted detail, UV mapping, rigging, animation, complex materials, or game-ready scene organization.

A `.blend` file is normally the editable source for Blender work. Export a `.glb` when the asset is needed in Godot.

An `.scad` file is normally the editable source for OpenSCAD work. Export an `.stl` or `.3mf` when the object is needed for 3D printing.

## Recommended Godot workflow

Godot supports several 3D scene formats, including glTF 2.0, Blender `.blend`, COLLADA `.dae`, OBJ, and FBX. For new game assets, prefer this workflow:

1. Model and animate in Blender.
2. Keep the editable `.blend` source in an appropriate source-assets location.
3. Export or save the runtime asset as binary glTF `.glb`.
4. Import the `.glb` into Godot.
5. Commit textures and any separate `.bin` files when using text `.gltf` rather than `.glb`.

Godot can import `.blend` files by calling Blender and converting them behind the scenes, but that workflow requires Blender to be installed. A `.glb` file is usually easier to reproduce across development machines.

## Recommended 3D-printing workflow

For printable mechanical parts:

1. Keep the parametric source in `.scad` or another CAD source format.
2. Generate `.stl` or `.3mf` from the source.
3. Import the generated mesh into a slicer such as PrusaSlicer, Cura, or OrcaSlicer.
4. Treat generated meshes as build artifacts unless there is a specific reason to preserve an exact historical mesh.

In this repository, `*.stl` is ignored by git because STL files can be regenerated from their `.scad` sources.

## References

- OpenSCAD: <https://openscad.org/>
- OpenSCAD documentation: <https://openscad.org/documentation.html>
- Blender: <https://www.blender.org/>
- Godot 3D format documentation: <https://docs.godotengine.org/en/stable/tutorials/assets_pipeline/importing_3d_scenes/available_formats.html>
