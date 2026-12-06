#!/usr/bin/env python3
"""
Download and convert Mike Pan's official Blender Cycles 'BMW27' demo scene
(https://download.blender.org/demo/test/BMW27.blend.zip) into Taranaki (.tnki) format.

Usage:
    python -m tools.port_bmw27_scene [--spp 1024] [--blender /path/to/blender]

The script downloads BMW27.blend.zip into data/scenes/bmw27/raw/, invokes Blender in
background mode to export evaluated/instanced meshes (converted from Z-up to Y-up) and
packed car textures, and writes data/scenes/bmw27/bmw27.tnki.
"""
import argparse
import glob
import math
import os
import shutil
import subprocess
import sys
import urllib.request
import zipfile
from pathlib import Path

BMW_URL = "https://download.blender.org/demo/test/BMW27.blend.zip"
REPO_ROOT = Path(__file__).resolve().parent.parent
SCENE_DIR = REPO_ROOT / "data" / "scenes" / "bmw27"


def find_blender(explicit: str | None = None) -> str:
    if explicit and os.path.exists(explicit):
        return explicit
    on_path = shutil.which("blender")
    if on_path:
        return on_path
    candidates = []
    if sys.platform == "win32":
        candidates.extend(sorted(glob.glob(r"C:\Program Files\Blender Foundation\Blender *\blender.exe"), reverse=True))
        candidates.extend(sorted(glob.glob(r"C:\Program Files (x86)\Blender Foundation\Blender *\blender.exe"), reverse=True))
    elif sys.platform == "darwin":
        candidates.append("/Applications/Blender.app/Contents/MacOS/Blender")
    else:
        candidates.extend(["/usr/bin/blender", "/usr/local/bin/blender", "/snap/bin/blender"])
    for c in candidates:
        if os.path.exists(c):
            return c
    raise FileNotFoundError(
        "Blender executable not found. Install Blender or pass --blender /path/to/blender."
    )


def download_and_extract_blend() -> Path:
    raw_dir = SCENE_DIR / "raw"
    raw_dir.mkdir(parents=True, exist_ok=True)
    zip_path = raw_dir / "BMW27.blend.zip"
    blend_path = raw_dir / "BMW27.blend"
    if not blend_path.exists():
        if not zip_path.exists():
            print(f"Downloading {BMW_URL}...")
            req = urllib.request.Request(BMW_URL, headers={"User-Agent": "Taranaki-Scene-Importer/1.0"})
            with urllib.request.urlopen(req, timeout=120) as resp:
                zip_path.write_bytes(resp.read())
        print(f"Extracting {zip_path}...")
        with zipfile.ZipFile(zip_path) as zf:
            for member in zf.namelist():
                if member.endswith("BMW27.blend") and "__MACOSX" not in member:
                    blend_path.write_bytes(zf.read(member))
                    break
    return blend_path


def run_blender_extraction(spp: int, width: int, height: int):
    """Executed inside Blender's Python interpreter."""
    import bpy  # type: ignore

    meshes_dir = SCENE_DIR / "meshes"
    tex_dir = SCENE_DIR / "textures"
    meshes_dir.mkdir(parents=True, exist_ok=True)
    tex_dir.mkdir(parents=True, exist_ok=True)

    # Unpack car textures cleanly as PNG/JPG files
    tex_map = {}
    for im in bpy.data.images:
        if im.name in ("Render Result", "Viewer Node", "bokeh.jpg", "backwindow.png"):
            continue
        clean_name = im.name.lower()
        out_path = tex_dir / clean_name
        im.filepath_raw = str(out_path)
        im.file_format = "PNG" if clean_name.endswith(".png") else "JPEG"
        im.save()
        tex_map[im.name] = f"textures/{clean_name}"
        print(f"Saved texture: {out_path}")

    # Collect evaluated triangles per material across all visible objects & collection instances
    depsgraph = bpy.context.evaluated_depsgraph_get()
    # mat_name -> (verts, norms, uvs, tris)
    groups: dict[str, tuple[list, list, list, list]] = {}

    for inst in depsgraph.object_instances:
        ob = inst.object
        if ob.type != "MESH" or ob.hide_render:
            continue
        # Skip the original Light plane; we author clean studio softboxes directly in .tnki
        if ob.name == "Light":
            continue
        me = ob.to_mesh()
        if me is None or len(me.polygons) == 0:
            if me is not None:
                ob.to_mesh_clear()
            continue

        me.calc_loop_triangles()
        uv_layer = me.uv_layers.active.data if me.uv_layers.active else None

        mat_w = inst.matrix_world
        mat_n = mat_w.to_3x3().inverted_safe().transposed()
        det_neg = mat_w.to_3x3().determinant() < 0.0

        mat_slots = [ms.material.name if ms.material else "Default" for ms in ob.material_slots]
        if not mat_slots:
            mat_slots = ["Default"]

        for tri in me.loop_triangles:
            m_name = mat_slots[tri.material_index] if tri.material_index < len(mat_slots) else mat_slots[0]
            if m_name not in groups:
                groups[m_name] = ([], [], [], [])
            gv, gn, gt, gf = groups[m_name]
            base_idx = len(gv) + 1
            loop_indices = list(tri.loops)
            if det_neg:
                loop_indices = [loop_indices[0], loop_indices[2], loop_indices[1]]

            for li in loop_indices:
                loop = me.loops[li]
                v = mat_w @ me.vertices[loop.vertex_index].co
                # Blender Z-up -> Taranaki Y-up: (x, z, -y)
                gv.append((v.x, v.z, -v.y))

                n_src = loop.normal if tri.use_smooth else tri.normal
                n = (mat_n @ n_src).normalized()
                gn.append((n.x, n.z, -n.y))

                if uv_layer is not None:
                    uv = uv_layer[li].uv
                    gt.append((uv.x, 1.0 - uv.y))
                else:
                    gt.append((0.0, 0.0))

            gf.append((base_idx, base_idx + 1, base_idx + 2))

        ob.to_mesh_clear()

    # Export each material group as an .obj mesh (disambiguate case-insensitive names on Windows!)
    exported_mats = []
    used_lower: set[str] = set()
    for m_name, (gv, gn, gt, gf) in sorted(groups.items()):
        if not gf:
            continue
        safe = "".join(c if c.isalnum() or c == "_" else "_" for c in m_name)
        if m_name == "HeadLightGlass":
            safe = "HeadLightBulb"
        elif m_name == "HeadlightGlass":
            safe = "HeadlightLens"
        elif safe.lower() in used_lower:
            safe = f"{safe}_{len(used_lower)}"
        used_lower.add(safe.lower())
        obj_path = meshes_dir / f"{safe}.obj"
        lines = [f"# BMW27 material group: {m_name} ({len(gf)} tris)\n"]
        for x, y, z in gv:
            lines.append(f"v {x:.6f} {y:.6f} {z:.6f}\n")
        for u, v in gt:
            lines.append(f"vt {u:.6f} {v:.6f}\n")
        for nx, ny, nz in gn:
            lines.append(f"vn {nx:.6f} {ny:.6f} {nz:.6f}\n")
        for i0, i1, i2 in gf:
            lines.append(f"f {i0}/{i0}/{i0} {i1}/{i1}/{i1} {i2}/{i2}/{i2}\n")
        obj_path.write_text("".join(lines), encoding="utf-8")
        exported_mats.append((m_name, safe, len(gf)))
        print(f"Exported {safe}.obj ({len(gf)} tris)")

    # Extract exact camera transform (converted Z-up -> Y-up)
    cam = bpy.context.scene.camera
    loc_b = cam.matrix_world.translation
    fwd_b = -cam.matrix_world.to_3x3().col[2]
    up_b = cam.matrix_world.to_3x3().col[1]

    origin = (loc_b.x, loc_b.z, -loc_b.y)
    fwd = (fwd_b.x, fwd_b.z, -fwd_b.y)
    up = (up_b.x, up_b.z, -up_b.y)
    target = (origin[0] + fwd[0] * 12.0, origin[1] + fwd[1] * 12.0 + 0.16, origin[2] + fwd[2] * 12.0)

    # Slightly wider 16:9 framing than 75mm so both cars have clean studio margins on all sides
    fov_deg = math.degrees(2.0 * math.atan(cam.data.sensor_width / (2.0 * cam.data.lens))) + 3.2
    focus_dist = cam.data.dof.focus_distance

    # Ensure CC0 studio HDRI exists (for silky automotive reflections across the curves!)
    hdri_path = REPO_ROOT / "data" / "textures" / "brown_photostudio_02_2k.hdr"
    if not hdri_path.exists():
        hdri_path.parent.mkdir(parents=True, exist_ok=True)
        print("Downloading CC0 studio HDRI (brown_photostudio_02_2k.hdr) from Poly Haven...")
        req = urllib.request.Request(
            "https://dl.polyhaven.org/file/ph-assets/HDRIs/hdr/2k/brown_photostudio_02_2k.hdr",
            headers={"User-Agent": "Taranaki-Scene-Importer/1.0"},
        )
        with urllib.request.urlopen(req, timeout=60) as resp:
            hdri_path.write_bytes(resp.read())

    # Map each BMW27 material to physically-based Taranaki BSDFs
    def material_toml(m_name: str) -> str:
        if m_name == "CarShellNew":
            # Iconic BMW 1M Valencia Metallic Copper-Orange with GTR1 Clearcoat
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "principled"
    albedo = [0.74, 0.092, 0.018]
    metallic = 0.80
    roughness = 0.22
    specular = 0.65
    clearcoat = 1.0
    clearcoat_gloss = 0.98"""
        elif m_name == "Floor":
            return """  [accel.shapes.bsdf]
  type = "roughplastic"
  distribution = "ggx"
  alpha = 0.20
  int_ior = 1.5
  ext_ior = 1.0
  albedo = [0.055, 0.064, 0.078]"""
        elif m_name == "Glass":
            # Dark showroom tinted automotive windshield & windows (single-sheet mesh)
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "principled"
    albedo = [0.015, 0.018, 0.022]
    metallic = 0.05
    roughness = 0.02
    specular = 1.0
    clearcoat = 1.0
    clearcoat_gloss = 1.0"""
        elif m_name == "HeadlightGlass":
            # Crystal-clear automotive polycarbonate headlight lens (thin-wall low-IOR dielectric so bulbs shine cleanly)
            return """  [accel.shapes.bsdf]
  type = "dielectric"
  int_ior = 1.06
  ext_ior = 1.0"""
        elif m_name == "HeadlightMatte":
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "roughplastic"
    distribution = "ggx"
    alpha = 0.22
    int_ior = 1.5
    ext_ior = 1.0
    albedo = [0.45, 0.48, 0.52]"""
        elif m_name == "HeadLightAngelEye":
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "diffuse"
    albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
  radiance = [11.0, 15.0, 18.5]"""
        elif m_name == "HeadLightGlass":
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "diffuse"
    albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
  radiance = [24.0, 28.0, 34.0]"""
        elif m_name == "Tailight":
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "principled"
    roughness = 0.12
    clearcoat = 1.0
    clearcoat_gloss = 0.95
      [accel.shapes.bsdf.bsdf.albedo]
      type = "bitmap"
      filename = "textures/tailight.jpg"
  [accel.shapes.emitter]
  type = "area"
  radiance = [3.6, 0.14, 0.06]"""
        elif m_name in ("Chrome", "HeadlightChrome"):
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "roughconductor"
    distribution = "ggx"
    alpha = [0.04, 0.04]
    eta = [0.20, 0.22, 0.25]
    kappa = [3.9, 3.6, 3.3]"""
        elif m_name == "ChromeMatte":
            # Brushed alloy multi-spoke BMW 1M wheel rims
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "roughconductor"
    distribution = "ggx"
    alpha = [0.16, 0.16]
    eta = [1.35, 0.95, 0.65]
    kappa = [6.5, 5.2, 4.3]"""
        elif m_name == "Brake":
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "principled"
    metallic = 0.65
    roughness = 0.34
      [accel.shapes.bsdf.bsdf.albedo]
      type = "bitmap"
      filename = "textures/brake.jpg\""""
        elif m_name == "TireRubber":
            # Deep black automotive rubber with sidewall bump texture (sidewall.jpg is a greyscale height map in BMW27)
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "bumpmap"
    scale = 0.18
      [accel.shapes.bsdf.bsdf.bitmap]
      type = "bitmap"
      filename = "textures/sidewall.jpg"
      raw = true
      [accel.shapes.bsdf.bsdf.bsdf]
      type = "principled"
      albedo = [0.016, 0.017, 0.019]
      roughness = 0.56
      specular = 0.28"""
        elif m_name == "Plate":
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "principled"
    roughness = 0.22
    clearcoat = 0.5
      [accel.shapes.bsdf.bsdf.albedo]
      type = "bitmap"
      filename = "textures/plate.png\""""
        elif m_name == "BMWBlue":
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "roughplastic"
    distribution = "ggx"
    alpha = 0.08
    albedo = [0.02, 0.22, 0.68]"""
        elif m_name == "BMWWhite":
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "roughplastic"
    distribution = "ggx"
    alpha = 0.08
    albedo = [0.82, 0.84, 0.86]"""
        elif m_name == "BMWSilver":
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "roughconductor"
    distribution = "ggx"
    alpha = [0.12, 0.12]"""
        elif m_name == "BMWBlack":
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "roughplastic"
    distribution = "ggx"
    alpha = 0.06
    albedo = [0.015, 0.015, 0.018]"""
        elif m_name == "BlackPlastic":
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "roughplastic"
    distribution = "ggx"
    alpha = 0.24
    albedo = [0.035, 0.036, 0.040]"""
        elif m_name == "MatteBlack":
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "roughplastic"
    distribution = "ggx"
    alpha = 0.55
    albedo = [0.025, 0.026, 0.028]"""
        elif m_name == "Material":
            # Brake calipers
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "principled"
    albedo = [0.55, 0.02, 0.02]
    metallic = 0.4
    roughness = 0.25
    clearcoat = 0.8"""
        else:
            return """  [accel.shapes.bsdf]
  type = "doublesided"
    [accel.shapes.bsdf.bsdf]
    type = "diffuse"
    albedo = [0.02, 0.02, 0.022]"""

    shape_blocks = []
    for m_name, safe, _ in exported_mats:
        shape_blocks.append(
            f'[[accel.shapes]]\ntype = "obj"\nname = "{safe}"\nfilename = "meshes/{safe}.obj"\n{material_toml(m_name)}\n'
        )

    tnki = f"""# BMW27 — Official Blender Cycles Demo Scene by Mike Pan (CC0)
name = "BMW27 - Automotive Studio (Blender Cycles Demo)"

[sampler]
type = "independent"
samples_per_pixel = {spp}
samples_per_progression = 16

[integrator]
type = "path"
max_depth = 10
rr_start_depth = 5
envmap_visible = false

[sensor]
type = "thinlens"
fov = {fov_deg:.4f}
aperture = 0.036
focus_dist = {focus_dist:.4f}
to_world = [
  {{ type = "lookat", origin = [{origin[0]:.5f}, {origin[1]:.5f}, {origin[2]:.5f}], target = [{target[0]:.5f}, {target[1]:.5f}, {target[2]:.5f}], up = [{up[0]:.5f}, {up[1]:.5f}, {up[2]:.5f}] }}
]

[sensor.film]
width = {width}
height = {height}

[sensor.film.filter]
type = "gaussian"

[accel]
type = "bvh"

# Sleek narrow overhead studio light ribbon (sweeps crisp automotive highlights along hood/roof without washing out windshield)
[[accel.shapes]]
type = "rectangle"
name = "StudioOverheadSoftbox"
to_world = [
  {{ type = "scaling", scale = [7.6, 1.0, 0.95] }},
  {{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = 180.0 }},
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = 28.0 }},
  {{ type = "translation", translate = [-0.4, 4.65, -2.8] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
  radiance = [5.4, 5.2, 5.0]

# Warm front-right key softbox (behind/right of camera so 100% out of frame, illuminating fenders, grilles & alloy rims)
[[accel.shapes]]
type = "rectangle"
name = "StudioKeySoftbox"
to_world = [
  {{ type = "scaling", scale = [4.2, 1.0, 1.5] }},
  {{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = 115.0 }},
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = 18.0 }},
  {{ type = "translation", translate = [-6.2, 3.4, 10.8] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
  radiance = [4.6, 4.3, 3.9]

# Cool overhead-rear rim accent strip (strictly above camera top frustum)
[[accel.shapes]]
type = "rectangle"
name = "StudioCoolAccent"
to_world = [
  {{ type = "scaling", scale = [5.8, 1.0, 1.4] }},
  {{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = 148.0 }},
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = 152.0 }},
  {{ type = "translation", translate = [5.8, 5.6, -10.5] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
  radiance = [3.8, 4.6, 6.2]

{"".join(shape_blocks)}
[[emitter]]
type = "environment"
filename = "../../textures/brown_photostudio_02_2k.hdr"
rescale = 0.22
"""
    tnki_path = SCENE_DIR / "bmw27.tnki"
    tnki_path.write_text(tnki, encoding="utf-8")
    print(f"Successfully wrote {tnki_path}!")


def main():
    # When invoked inside Blender, arguments after "--" are passed here
    if "--extract" in sys.argv:
        idx = sys.argv.index("--")
        sub_args = sys.argv[idx + 1 :]
        ap = argparse.ArgumentParser()
        ap.add_argument("--extract", action="store_true")
        ap.add_argument("--spp", type=int, default=1024)
        ap.add_argument("--width", type=int, default=1280)
        ap.add_argument("--height", type=int, default=720)
        args = ap.parse_args(sub_args)
        run_blender_extraction(args.spp, args.width, args.height)
        return

    ap = argparse.ArgumentParser(description="Port Blender's official BMW27 demo scene to Taranaki .tnki")
    ap.add_argument("--spp", type=int, default=1024)
    ap.add_argument("--width", type=int, default=1280)
    ap.add_argument("--height", type=int, default=720)
    ap.add_argument("--blender", default=None, help="Path to Blender executable")
    args = ap.parse_args()

    blender_exe = find_blender(args.blender)
    blend_path = download_and_extract_blend()
    cmd = [
        blender_exe,
        "--background",
        str(blend_path),
        "--python",
        str(Path(__file__).resolve()),
        "--",
        "--extract",
        "--spp",
        str(args.spp),
        "--width",
        str(args.width),
        "--height",
        str(args.height),
    ]
    print("Running Blender extraction:", " ".join(cmd))
    subprocess.run(cmd, check=True)


if __name__ == "__main__":
    main()
