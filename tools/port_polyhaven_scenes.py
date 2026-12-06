#!/usr/bin/env python3
"""
Downloads CC0 3D models and studio HDRIs from Poly Haven (https://polyhaven.com)
and converts them into Taranaki (.tnki) scenes using the Disney Principled BSDF,
Normal Mapping, Dielectric glass, and SAH BVH acceleration.
"""

import json
import math
import os
import struct
import urllib.request
from pathlib import Path
import numpy as np

HEADERS = {"User-Agent": "TaranakiRenderer/1.0 (https://github.com/Weiphil/taranaki)"}
ROOT = Path(__file__).resolve().parent.parent
SCENES_ROOT = ROOT / "data" / "scenes" / "polyhaven"
TEXTURES_ROOT = ROOT / "data" / "textures"


def download_file(url: str, dest: Path):
    dest.parent.mkdir(parents=True, exist_ok=True)
    if dest.exists() and dest.stat().st_size > 0:
        return
    print(f"  Downloading {url} -> {dest.relative_to(ROOT)} ...")
    req = urllib.request.Request(url, headers=HEADERS)
    with urllib.request.urlopen(req) as resp, open(dest, "wb") as f:
        f.write(resp.read())


def fetch_json(url: str) -> dict:
    req = urllib.request.Request(url, headers=HEADERS)
    with urllib.request.urlopen(req) as resp:
        return json.loads(resp.read().decode("utf-8"))


def download_polyhaven_hdri(hdri_id: str, res: str = "2k") -> str:
    dest = TEXTURES_ROOT / f"{hdri_id}_{res}.hdr"
    if not dest.exists():
        info = fetch_json(f"https://api.polyhaven.com/files/{hdri_id}")
        url = info["hdri"][res]["hdr"]["url"]
        download_file(url, dest)
    return f"data/textures/{hdri_id}_{res}.hdr"


def quat_to_mat4(q):
    x, y, z, w = q
    xx, yy, zz = x * x, y * y, z * z
    xy, xz, yz = x * y, x * z, y * z
    wx, wy, wz = w * x, w * y, w * z
    return np.array([
        [1.0 - 2.0 * (yy + zz), 2.0 * (xy - wz),       2.0 * (xz + wy),       0.0],
        [2.0 * (xy + wz),       1.0 - 2.0 * (xx + zz), 2.0 * (yz - wx),       0.0],
        [2.0 * (xz - wy),       2.0 * (yz + wx),       1.0 - 2.0 * (xx + yy), 0.0],
        [0.0,                   0.0,                   0.0,                   1.0],
    ], dtype=np.float64)


def node_local_matrix(node: dict) -> np.ndarray:
    if "matrix" in node:
        # glTF matrices are column-major
        return np.array(node["matrix"], dtype=np.float64).reshape((4, 4)).T
    t = node.get("translation", [0.0, 0.0, 0.0])
    r = node.get("rotation", [0.0, 0.0, 0.0, 1.0])
    s = node.get("scale", [1.0, 1.0, 1.0])
    T = np.eye(4, dtype=np.float64)
    T[:3, 3] = t
    R = quat_to_mat4(r)
    S = np.diag([s[0], s[1], s[2], 1.0])
    return T @ R @ S


def read_accessor(gltf: dict, bin_data: bytes, acc_idx: int) -> np.ndarray:
    acc = gltf["accessors"][acc_idx]
    bv = gltf["bufferViews"][acc["bufferView"]]
    offset = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
    count = acc["count"]
    comp_type = acc["componentType"]
    acc_type = acc["type"]

    num_comps = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}[acc_type]
    dtype_map = {
        5120: (np.int8, 1),
        5121: (np.uint8, 1),
        5122: (np.int16, 2),
        5123: (np.uint16, 2),
        5125: (np.uint32, 4),
        5126: (np.float32, 4),
    }
    np_dtype, comp_size = dtype_map[comp_type]
    elem_size = num_comps * comp_size
    stride = bv.get("byteStride", elem_size)

    if stride == elem_size:
        arr = np.frombuffer(bin_data, dtype=np_dtype, count=count * num_comps, offset=offset)
        return arr.reshape((count, num_comps)) if num_comps > 1 else arr
    else:
        out = np.empty((count, num_comps), dtype=np_dtype)
        for i in range(count):
            start = offset + i * stride
            out[i] = np.frombuffer(bin_data, dtype=np_dtype, count=num_comps, offset=start)
        return out if num_comps > 1 else out[:, 0]


def download_and_extract_gltf(
    asset_id: str,
    scene_dir: Path,
    res: str = "2k",
    extra_transform: np.ndarray = None,
    node_overrides: dict = None,
    prefix: str = "",
):
    """
    Downloads a Poly Haven glTF asset and writes one world-space .obj per material
    into scene_dir/meshes/, returning a list of (obj_rel_path, mat_info) and the combined bbox.
    """
    info = fetch_json(f"https://api.polyhaven.com/files/{asset_id}")
    gltf_entry = info["gltf"][res]["gltf"]
    gltf_url = gltf_entry["url"]
    gltf_path = scene_dir / f"{asset_id}_{res}.gltf"
    download_file(gltf_url, gltf_path)

    for rel_path, file_meta in gltf_entry.get("include", {}).items():
        download_file(file_meta["url"], scene_dir / rel_path)

    gltf = json.loads(gltf_path.read_text(encoding="utf-8"))
    bin_uri = gltf["buffers"][0]["uri"]
    bin_data = (scene_dir / bin_uri).read_bytes()

    # Traverse scene graph
    nodes = gltf.get("nodes", [])
    parent_map = {}
    for idx, nd in enumerate(nodes):
        for ch in nd.get("children", []):
            parent_map[ch] = idx

    roots = [i for i in range(len(nodes)) if i not in parent_map]

    # Collect per-material geometry: mat_idx -> list of (positions, normals, uvs, indices)
    mat_geoms = {}
    bbox_min = np.array([np.inf, np.inf, np.inf], dtype=np.float64)
    bbox_max = np.array([-np.inf, -np.inf, -np.inf], dtype=np.float64)

    def visit(node_idx: int, parent_mat: np.ndarray):
        nonlocal bbox_min, bbox_max
        nd = dict(nodes[node_idx])
        if node_overrides and nd.get("name") in node_overrides:
            nd.update(node_overrides[nd["name"]])
        world_mat = parent_mat @ node_local_matrix(nd)
        if "mesh" in nd:
            mesh = gltf["meshes"][nd["mesh"]]
            normal_mat = np.linalg.inv(world_mat[:3, :3]).T
            for prim in mesh.get("primitives", []):
                attrs = prim["attributes"]
                pos = read_accessor(gltf, bin_data, attrs["POSITION"]).astype(np.float64)
                ones = np.ones((pos.shape[0], 1), dtype=np.float64)
                pos_w = (world_mat @ np.hstack([pos, ones]).T).T[:, :3]

                bbox_min = np.minimum(bbox_min, pos_w.min(axis=0))
                bbox_max = np.maximum(bbox_max, pos_w.max(axis=0))

                if "NORMAL" in attrs:
                    nrm = read_accessor(gltf, bin_data, attrs["NORMAL"]).astype(np.float64)
                    nrm_w = (normal_mat @ nrm.T).T
                    norms = np.linalg.norm(nrm_w, axis=1, keepdims=True)
                    nrm_w = nrm_w / np.maximum(norms, 1e-12)
                else:
                    nrm_w = None

                if "TEXCOORD_0" in attrs:
                    uv = read_accessor(gltf, bin_data, attrs["TEXCOORD_0"]).astype(np.float64).copy()
                    # Convert glTF top-left UV to OBJ/Taranaki bottom-left UV
                    uv[:, 1] = 1.0 - uv[:, 1]
                else:
                    uv = None

                if "indices" in prim:
                    idx_arr = read_accessor(gltf, bin_data, prim["indices"]).astype(np.int64).reshape((-1, 3))
                else:
                    idx_arr = np.arange(pos_w.shape[0], dtype=np.int64).reshape((-1, 3))

                mat_idx = prim.get("material", 0)
                mat_geoms.setdefault(mat_idx, []).append((pos_w, nrm_w, uv, idx_arr))

        for ch in nd.get("children", []):
            visit(ch, world_mat)

    root_mat = extra_transform if extra_transform is not None else np.eye(4, dtype=np.float64)
    for r in roots:
        visit(r, root_mat)

    # Write one .obj per material
    meshes_dir = scene_dir / "meshes"
    meshes_dir.mkdir(parents=True, exist_ok=True)
    textures = gltf.get("textures", [])
    images = gltf.get("images", [])
    materials = gltf.get("materials", [])

    def tex_uri(tex_info):
        if not tex_info:
            return None
        t_idx = tex_info["index"]
        img_idx = textures[t_idx]["source"]
        return images[img_idx]["uri"]

    exported_parts = []
    for mat_idx, chunks in mat_geoms.items():
        mat = materials[mat_idx] if mat_idx < len(materials) else {"name": f"mat_{mat_idx}"}
        mat_name = mat.get("name", f"mat_{mat_idx}")
        obj_name = f"{prefix}{mat_name}.obj" if prefix else f"{mat_name}.obj"
        obj_path = meshes_dir / obj_name

        lines = [f"# Exported from Poly Haven CC0 glTF ({asset_id})\n", f"o {mat_name}\n"]
        v_off = 1
        for pos_w, nrm_w, uv, idx_arr in chunks:
            for v in pos_w:
                lines.append(f"v {v[0]:.6f} {v[1]:.6f} {v[2]:.6f}\n")
            if uv is not None:
                for t in uv:
                    lines.append(f"vt {t[0]:.6f} {t[1]:.6f}\n")
            if nrm_w is not None:
                for n in nrm_w:
                    lines.append(f"vn {n[0]:.6f} {n[1]:.6f} {n[2]:.6f}\n")
            has_uv = uv is not None
            has_n = nrm_w is not None
            for tri in idx_arr:
                i0, i1, i2 = tri[0] + v_off, tri[1] + v_off, tri[2] + v_off
                if has_uv and has_n:
                    lines.append(f"f {i0}/{i0}/{i0} {i1}/{i1}/{i1} {i2}/{i2}/{i2}\n")
                elif has_uv:
                    lines.append(f"f {i0}/{i0} {i1}/{i1} {i2}/{i2}\n")
                elif has_n:
                    lines.append(f"f {i0}//{i0} {i1}//{i1} {i2}//{i2}\n")
                else:
                    lines.append(f"f {i0} {i1} {i2}\n")
            v_off += pos_w.shape[0]
        obj_path.write_text("".join(lines), encoding="utf-8")

        pbr = mat.get("pbrMetallicRoughness", {})
        base_tex = tex_uri(pbr.get("baseColorTexture"))
        mr_tex = tex_uri(pbr.get("metallicRoughnessTexture"))
        norm_tex = tex_uri(mat.get("normalTexture"))
        alpha_mode = mat.get("alphaMode", "OPAQUE")
        exts = mat.get("extensions", {})
        is_glass = (
            ("KHR_materials_transmission" in exts and base_tex is None)
            or alpha_mode == "BLEND"
            or "glass" in mat_name.lower()
            or mat_name.endswith("_lens")
        )
        metallic_factor = pbr.get("metallicFactor", 1.0)
        roughness_factor = pbr.get("roughnessFactor", 1.0)
        base_factor = pbr.get("baseColorFactor", [0.8, 0.8, 0.8, 1.0])[:3]

        exported_parts.append({
            "obj": f"meshes/{obj_name}",
            "mat_name": mat_name,
            "base_tex": base_tex,
            "mr_tex": mr_tex,
            "norm_tex": norm_tex,
            "is_glass": is_glass,
            "metallic_factor": metallic_factor,
            "roughness_factor": roughness_factor,
            "base_factor": base_factor,
        })

    return exported_parts, bbox_min, bbox_max


def format_principled_shape(part: dict, extra_principled: dict = None) -> str:
    extra = extra_principled or {}
    lines = [
        "[[accel.shapes]]",
        'type = "obj"',
        f'filename = "{part["obj"]}"',
    ]

    if part["is_glass"]:
        lines += [
            "[accel.shapes.bsdf]",
            'type = "dielectric"',
            "int_ior = 1.52",
            "ext_ior = 1.000277",
        ]
        return "\n".join(lines)

    # Build principled fields
    p_lines = ['type = "principled"']
    if part["base_tex"]:
        p_lines.append(f'base_color = {{ type = "bitmap", filename = "{part["base_tex"]}" }}')
    else:
        bf = part["base_factor"]
        p_lines.append(f"base_color = [{bf[0]:.4f}, {bf[1]:.4f}, {bf[2]:.4f}]")

    if part["mr_tex"]:
        p_lines.append(f'roughness = {{ type = "bitmap", filename = "{part["mr_tex"]}" }}')
        if part["metallic_factor"] == 0.0 and "metallic" not in extra:
            p_lines.append("metallic = 0.0")
        elif "metallic" not in extra:
            p_lines.append(f'metallic = {{ type = "bitmap", filename = "{part["mr_tex"]}" }}')
    else:
        if "roughness" not in extra:
            p_lines.append(f'roughness = {part["roughness_factor"]:.4f}')
        if "metallic" not in extra:
            p_lines.append(f'metallic = {part["metallic_factor"]:.4f}')

    for k, v in extra.items():
        if isinstance(v, float):
            p_lines.append(f"{k} = {v:.4f}")
        else:
            p_lines.append(f"{k} = {v}")

    if part["norm_tex"]:
        lines += [
            "[accel.shapes.bsdf]",
            'type = "normalmap"',
            f'bitmap = {{ filename = "{part["norm_tex"]}" }}',
            "[accel.shapes.bsdf.bsdf]",
        ] + p_lines
    else:
        lines += ["[accel.shapes.bsdf]"] + p_lines

    return "\n".join(lines)


def make_ground_plane(y_level: float, color0, color1=None, roughness=0.35, metallic=0.0, clearcoat=0.25) -> str:
    if color1 is None:
        base_str = f"base_color = [{color0[0]:.4f}, {color0[1]:.4f}, {color0[2]:.4f}]"
    else:
        base_str = (
            f'base_color = {{ type = "checkerboard", color0 = [{color0[0]:.3f}, {color0[1]:.3f}, {color0[2]:.3f}], '
            f'color1 = [{color1[0]:.3f}, {color1[1]:.3f}, {color1[2]:.3f}], '
            f'transform = [{{ type = "scaling", scale = [16.0, 16.0] }}] }}'
        )
    return f"""[[accel.shapes]]
type = "rectangle"
to_world = [
  {{ type = "translation", v = [0.0, {y_level:.5f}, 0.0] }},
  {{ type = "scaling", scale = [8.0, 1.0, 8.0] }},
]
[accel.shapes.bsdf]
type = "principled"
{base_str}
roughness = {roughness:.3f}
metallic = {metallic:.3f}
clearcoat = {clearcoat:.3f}
clearcoat_gloss = 0.85"""


def build_chess_scene(hdri_rel: str):
    print("\n=== Building Scene 1: Poly Haven CC0 Chess Set (chess_set) ===")
    scene_dir = SCENES_ROOT / "chess_set"
    parts, bmin, bmax = download_and_extract_gltf("chess_set", scene_dir, res="2k")
    print(f"  BBox: min={bmin.round(4)}, max={bmax.round(4)}")

    shape_blocks = []
    for p in parts:
        extra = {"clearcoat": 0.45, "clearcoat_gloss": 0.88, "spec_tint": 0.2}
        shape_blocks.append(format_principled_shape(p, extra))

    shape_blocks.append(make_ground_plane(
        float(bmin[1]),
        color0=[0.09, 0.08, 0.07],
        roughness=0.28,
        metallic=0.1,
        clearcoat=0.4,
    ))

    # Camera looking across the chess battle at a dramatic 3/4 low angle
    tnki = f"""# Poly Haven CC0 Scene: Chess Set (https://polyhaven.com/a/chess_set)
name = "Poly Haven Chess Set"

[sampler]
type = "independent"
samples_per_pixel = 512
samples_per_progression = 32

[integrator]
type = "path"
max_depth = 8

[sensor]
type = "thinlens"
fov = 45.0
aperture = 0.0025
focus_dist = 0.62
to_world = [
  {{ type = "lookat", origin = [0.42, 0.30, 0.46], target = [0.0, 0.04, -0.02], up = [0.0, 1.0, 0.0] }},
]

[sensor.film]
width = 1024
height = 576

[accel]
type = "bvh"

{chr(10).join(shape_blocks)}

[[emitter]]
type = "environment"
filename = "{hdri_rel}"
scale = 1.15
to_world = [
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = 125.0 }},
]
"""
    (scene_dir / "chess_set.tnki").write_text(tnki, encoding="utf-8")


def build_camera_scene(hdri_rel: str):
    print("\n=== Building Scene 2: Poly Haven CC0 Vintage SLR Camera (Camera_01) ===")
    scene_dir = SCENES_ROOT / "vintage_camera"
    parts, bmin, bmax = download_and_extract_gltf("Camera_01", scene_dir, res="2k")
    print(f"  BBox: min={bmin.round(4)}, max={bmax.round(4)}")

    shape_blocks = []
    for p in parts:
        extra = {"clearcoat": 0.2, "clearcoat_gloss": 0.85}
        shape_blocks.append(format_principled_shape(p, extra))

    shape_blocks.append(make_ground_plane(
        float(bmin[1]),
        color0=[0.14, 0.11, 0.09],
        roughness=0.32,
        metallic=0.05,
        clearcoat=0.3,
    ))

    tnki = f"""# Poly Haven CC0 Scene: Vintage SLR Camera (https://polyhaven.com/a/Camera_01)
name = "Poly Haven Vintage Camera"

[sampler]
type = "independent"
samples_per_pixel = 512
samples_per_progression = 32

[integrator]
type = "path"
max_depth = 10

[sensor]
type = "thinlens"
fov = 38.0
aperture = 0.0012
focus_dist = 0.31
to_world = [
  {{ type = "lookat", origin = [0.17, 0.12, 0.26], target = [-0.01, 0.04, 0.02], up = [0.0, 1.0, 0.0] }},
]

[sensor.film]
width = 1024
height = 576

[accel]
type = "bvh"

{chr(10).join(shape_blocks)}

[[emitter]]
type = "environment"
filename = "{hdri_rel}"
scale = 1.25
to_world = [
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = 40.0 }},
]
"""
    (scene_dir / "vintage_camera.tnki").write_text(tnki, encoding="utf-8")


def build_lantern_goblets_scene(hdri_rel: str):
    print("\n=== Building Scene 3: Antique Brass Lantern & Goblets Still Life ===")
    scene_dir = SCENES_ROOT / "alchemist_lantern"

    # Place Lantern slightly to the left
    T_lantern = np.eye(4, dtype=np.float64)
    T_lantern[:3, 3] = [-0.20, 0.0, -0.02]
    l_parts, l_min, l_max = download_and_extract_gltf(
        "Lantern_01", scene_dir, res="2k", extra_transform=T_lantern, prefix="lantern_"
    )

    # Place Brass Goblets to the right/foreground
    T_goblets = np.eye(4, dtype=np.float64)
    T_goblets[:3, 3] = [0.14, 0.0, 0.03]
    g_parts, g_min, g_max = download_and_extract_gltf(
        "brass_goblets", scene_dir, res="2k", extra_transform=T_goblets, prefix="goblets_"
    )

    print(f"  Lantern BBox: {l_min.round(4)} -> {l_max.round(4)}")
    print(f"  Goblets BBox: {g_min.round(4)} -> {g_max.round(4)}")

    shape_blocks = []
    for p in l_parts + g_parts:
        shape_blocks.append(format_principled_shape(p, {"anisotropic": 0.25}))

    # Warm glowing candle/flame sphere inside the hurricane lantern's glass globe
    flame_center = [float((l_min[0] + l_max[0]) * 0.5), float(l_min[1] + 0.095), float((l_min[2] + l_max[2]) * 0.5)]
    shape_blocks.append(f"""[[accel.shapes]]
type = "sphere"
radius = 0.018
to_world = [
  {{ type = "translation", v = [{flame_center[0]:.4f}, {flame_center[1]:.4f}, {flame_center[2]:.4f}] }},
]
[accel.shapes.emitter]
type = "area"
radiance = [48.0, 24.0, 6.0]
[accel.shapes.bsdf]
type = "diffuse"
albedo = [1.0, 0.8, 0.4]""")

    y_floor = float(min(l_min[1], g_min[1]))
    shape_blocks.append(make_ground_plane(
        y_floor,
        color0=[0.08, 0.07, 0.065],
        roughness=0.26,
        metallic=0.15,
        clearcoat=0.35,
    ))

    tnki = f"""# Poly Haven CC0 Scene: Antique Hurricane Lantern & Brass Goblets (Lantern_01 + brass_goblets)
name = "Antique Brass Lantern & Goblets"

[sampler]
type = "independent"
samples_per_pixel = 512
samples_per_progression = 32

[integrator]
type = "path"
max_depth = 10

[sensor]
type = "thinlens"
fov = 44.0
aperture = 0.0025
focus_dist = 0.92
to_world = [
  {{ type = "lookat", origin = [0.05, 0.30, 0.92], target = [0.04, 0.14, 0.02], up = [0.0, 1.0, 0.0] }},
]

[sensor.film]
width = 1024
height = 576

[accel]
type = "bvh"

{chr(10).join(shape_blocks)}

[[emitter]]
type = "environment"
filename = "{hdri_rel}"
scale = 1.05
to_world = [
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = 75.0 }},
]
"""
    (scene_dir / "alchemist_lantern.tnki").write_text(tnki, encoding="utf-8")


def build_tea_set_scene(hdri_rel: str):
    print("\n=== Building Scene 4: Porcelain & Gold Tea Set (tea_set_01) ===")
    scene_dir = SCENES_ROOT / "porcelain_tea_set"

    # Arrange the 10-piece tea service into a cohesive tabletop composition:
    # - Teapot + lid rotated 55 deg on the left
    # - Sugar bowl + lid in the center-back
    # - Two teacups nested inside their two circular saucers in the foreground
    # - Decorative plates framing the background
    angle_rad = math.radians(55.0)
    q_teapot = [0.0, math.sin(angle_rad * 0.5), 0.0, math.cos(angle_rad * 0.5)]
    overrides = {
        "tea_set_01_teapot_01": {"translation": [-0.13, 0.0, -0.01], "rotation": q_teapot},
        "tea_set_01_teapot_01_lid": {"translation": [-0.13, 0.0015, -0.01], "rotation": q_teapot},
        "tea_set_01_sugar_cup_01": {"translation": [0.04, 0.0, -0.05]},
        "tea_set_01_sugar_cup_01_lid": {"translation": [0.04, 0.0003, -0.05]},
        "tea_set_01_saucer_circular_04": {"translation": [-0.03, 0.0, 0.11]},
        "tea_set_01_cup_small_01": {"translation": [-0.03, 0.002, 0.11]},
        "tea_set_01_saucer_circular_03": {"translation": [0.15, 0.0, 0.06]},
        "tea_set_01_cup_small_02": {"translation": [0.15, 0.002, 0.06]},
        "tea_set_01_plate_large_circular_03": {"translation": [0.18, 0.0, -0.11]},
        "tea_set_01_plate_large_square_01": {"translation": [-0.05, 0.0, -0.18]},
    }

    parts, bmin, bmax = download_and_extract_gltf(
        "tea_set_01", scene_dir, res="2k", node_overrides=overrides
    )
    print(f"  BBox: min={bmin.round(4)}, max={bmax.round(4)}")

    shape_blocks = []
    for p in parts:
        # Glazed porcelain with gold trim: clearcoat varnish over principled base
        extra = {"clearcoat": 1.0, "clearcoat_gloss": 0.92, "spec_tint": 0.15}
        shape_blocks.append(format_principled_shape(p, extra))

    shape_blocks.append(make_ground_plane(
        float(bmin[1]),
        color0=[0.16, 0.12, 0.09],
        roughness=0.25,
        metallic=0.05,
        clearcoat=0.5,
    ))

    tnki = f"""# Poly Haven CC0 Scene: Porcelain & Gold Tea Set (https://polyhaven.com/a/tea_set_01)
name = "Porcelain & Gold Tea Set"

[sampler]
type = "independent"
samples_per_pixel = 512
samples_per_progression = 32

[integrator]
type = "path"
max_depth = 8

[sensor]
type = "thinlens"
fov = 40.0
aperture = 0.002
focus_dist = 0.62
to_world = [
  {{ type = "lookat", origin = [0.22, 0.28, 0.54], target = [0.01, 0.05, -0.01], up = [0.0, 1.0, 0.0] }},
]

[sensor.film]
width = 1024
height = 576

[accel]
type = "bvh"

{chr(10).join(shape_blocks)}

[[emitter]]
type = "environment"
filename = "{hdri_rel}"
scale = 1.2
to_world = [
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = 150.0 }},
]
"""
    (scene_dir / "porcelain_tea_set.tnki").write_text(tnki, encoding="utf-8")


def build_marble_bust_scene(hdri_rel: str):
    print("\n=== Building Scene 5: Classical Marble Bust (marble_bust_01) ===")
    scene_dir = SCENES_ROOT / "marble_bust"
    parts, bmin, bmax = download_and_extract_gltf("marble_bust_01", scene_dir, res="2k")
    print(f"  BBox: min={bmin.round(4)}, max={bmax.round(4)}")

    shape_blocks = []
    for p in parts:
        # Classical Carrara marble: subtle thin-subsurface flatness + sheen + soft polish clearcoat
        extra = {"flatness": 0.35, "sheen": 0.25, "sheen_tint": 0.2, "clearcoat": 0.3, "clearcoat_gloss": 0.8}
        shape_blocks.append(format_principled_shape(p, extra))

    shape_blocks.append(make_ground_plane(
        float(bmin[1]),
        color0=[0.07, 0.07, 0.075],
        roughness=0.22,
        metallic=0.1,
        clearcoat=0.45,
    ))

    tnki = f"""# Poly Haven CC0 Scene: Classical Marble Bust (https://polyhaven.com/a/marble_bust_01)
name = "Classical Marble Bust"

[sampler]
type = "independent"
samples_per_pixel = 512
samples_per_progression = 32

[integrator]
type = "path"
max_depth = 8

[sensor]
type = "thinlens"
fov = 46.0
aperture = 0.002
focus_dist = 1.25
to_world = [
  {{ type = "lookat", origin = [0.42, 0.36, 1.18], target = [0.01, 0.25, 0.0], up = [0.0, 1.0, 0.0] }},
]

[sensor.film]
width = 1024
height = 576

[accel]
type = "bvh"

{chr(10).join(shape_blocks)}

[[emitter]]
type = "environment"
filename = "{hdri_rel}"
scale = 1.15
to_world = [
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = 65.0 }},
]
"""
    (scene_dir / "marble_bust.tnki").write_text(tnki, encoding="utf-8")


def build_treasure_chest_scene(hdri_rel: str):
    print("\n=== Building Scene 6: Iron-Bound Pirate Treasure Chest (treasure_chest) ===")
    scene_dir = SCENES_ROOT / "treasure_chest"
    parts, bmin, bmax = download_and_extract_gltf("treasure_chest", scene_dir, res="2k")
    print(f"  BBox: min={bmin.round(4)}, max={bmax.round(4)}")

    shape_blocks = []
    for p in parts:
        extra = {"clearcoat": 0.25, "clearcoat_gloss": 0.82}
        shape_blocks.append(format_principled_shape(p, extra))

    shape_blocks.append(make_ground_plane(
        float(bmin[1]),
        color0=[0.09, 0.08, 0.07],
        roughness=0.30,
        metallic=0.08,
        clearcoat=0.35,
    ))

    tnki = f"""# Poly Haven CC0 Scene: Iron-Bound Treasure Chest (https://polyhaven.com/a/treasure_chest)
name = "Iron-Bound Treasure Chest"

[sampler]
type = "independent"
samples_per_pixel = 512
samples_per_progression = 32

[integrator]
type = "path"
max_depth = 8

[sensor]
type = "thinlens"
fov = 48.0
aperture = 0.0025
focus_dist = 1.84
to_world = [
  {{ type = "lookat", origin = [1.05, 0.72, 1.48], target = [0.0, 0.28, 0.0], up = [0.0, 1.0, 0.0] }},
]

[sensor.film]
width = 1024
height = 576

[accel]
type = "bvh"

{chr(10).join(shape_blocks)}

[[emitter]]
type = "environment"
filename = "{hdri_rel}"
scale = 1.25
to_world = [
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = 110.0 }},
]
"""
    (scene_dir / "treasure_chest.tnki").write_text(tnki, encoding="utf-8")


def build_retro_walkman_scene(hdri_rel: str):
    print("\n=== Building Scene 7: Retro Cassette Walkman & Twin-Bell Alarm Clock ===")
    scene_dir = SCENES_ROOT / "retro_walkman"

    # Place Cassette Player on the left, lifted so its base (y=-0.1108) rests on y=0, angled 18 deg
    ang1 = math.radians(18.0)
    R1 = np.array([
        [ math.cos(ang1), 0.0, math.sin(ang1), -0.09],
        [ 0.0,            1.0, 0.0,             0.1108],
        [-math.sin(ang1), 0.0, math.cos(ang1),  0.01],
        [ 0.0,            0.0, 0.0,             1.0],
    ], dtype=np.float64)
    c_parts, c_min, c_max = download_and_extract_gltf(
        "cassette_player", scene_dir, res="2k", extra_transform=R1, prefix="walkman_"
    )

    # Place Twin-Bell Alarm Clock on the right, angled -22 deg
    ang2 = math.radians(-22.0)
    R2 = np.array([
        [ math.cos(ang2), 0.0, math.sin(ang2),  0.09],
        [ 0.0,            1.0, 0.0,             0.0012],
        [-math.sin(ang2), 0.0, math.cos(ang2), -0.01],
        [ 0.0,            0.0, 0.0,             1.0],
    ], dtype=np.float64)
    a_parts, a_min, a_max = download_and_extract_gltf(
        "alarm_clock_01", scene_dir, res="2k", extra_transform=R2, prefix="clock_"
    )

    print(f"  Walkman BBox: {c_min.round(4)} -> {c_max.round(4)}")
    print(f"  Clock BBox:   {a_min.round(4)} -> {a_max.round(4)}")

    shape_blocks = []
    for p in c_parts + a_parts:
        shape_blocks.append(format_principled_shape(p, {"clearcoat": 0.25, "clearcoat_gloss": 0.88}))

    y_floor = float(min(c_min[1], a_min[1]))
    shape_blocks.append(make_ground_plane(
        y_floor,
        color0=[0.11, 0.10, 0.09],
        roughness=0.26,
        metallic=0.08,
        clearcoat=0.4,
    ))

    tnki = f"""# Poly Haven CC0 Scene: Retro Cassette Walkman & Twin-Bell Alarm Clock
name = "Retro Walkman & Alarm Clock"

[sampler]
type = "independent"
samples_per_pixel = 512
samples_per_progression = 32

[integrator]
type = "path"
max_depth = 10

[sensor]
type = "thinlens"
fov = 42.0
aperture = 0.0012
focus_dist = 0.69
to_world = [
  {{ type = "lookat", origin = [0.06, 0.23, 0.68], target = [0.0, 0.10, 0.0], up = [0.0, 1.0, 0.0] }},
]

[sensor.film]
width = 1024
height = 576

[accel]
type = "bvh"

{chr(10).join(shape_blocks)}

[[emitter]]
type = "environment"
filename = "{hdri_rel}"
scale = 1.25
to_world = [
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = 55.0 }},
]
"""
    (scene_dir / "retro_walkman.tnki").write_text(tnki, encoding="utf-8")


def build_sculpted_statues_scene(hdri_rel: str):
    print("\n=== Building Scene 8: Sculpted Marble Horse & Carved Rosewood Elephant ===")
    scene_dir = SCENES_ROOT / "sculpted_statues"

    # Horse statue on the left, rotated 28 deg so we see its profile & three-quarter detail
    ang1 = math.radians(28.0)
    R1 = np.array([
        [ math.cos(ang1), 0.0, math.sin(ang1), -0.095],
        [ 0.0,            1.0, 0.0,             0.0],
        [-math.sin(ang1), 0.0, math.cos(ang1), -0.01],
        [ 0.0,            0.0, 0.0,             1.0],
    ], dtype=np.float64)
    h_parts, h_min, h_max = download_and_extract_gltf(
        "horse_statue_01", scene_dir, res="2k", extra_transform=R1, prefix="horse_"
    )

    # Carved wooden elephant on the right/foreground, scaled 1.35x and rotated 25 deg toward viewer
    ang2 = math.radians(25.0)
    s2 = 1.35
    R2 = np.array([
        [ s2 * math.cos(ang2), 0.0, s2 * math.sin(ang2),  0.115],
        [ 0.0,                 s2,  0.0,                  0.0008],
        [-s2 * math.sin(ang2), 0.0, s2 * math.cos(ang2),  0.035],
        [ 0.0,                 0.0, 0.0,                  1.0],
    ], dtype=np.float64)
    e_parts, e_min, e_max = download_and_extract_gltf(
        "carved_wooden_elephant", scene_dir, res="2k", extra_transform=R2, prefix="elephant_"
    )

    print(f"  Horse BBox:    {h_min.round(4)} -> {h_max.round(4)}")
    print(f"  Elephant BBox: {e_min.round(4)} -> {e_max.round(4)}")

    shape_blocks = []
    for p in h_parts:
        shape_blocks.append(format_principled_shape(
            p, {"flatness": 0.25, "clearcoat": 0.45, "clearcoat_gloss": 0.88}
        ))
    for p in e_parts:
        shape_blocks.append(format_principled_shape(
            p, {"clearcoat": 0.65, "clearcoat_gloss": 0.90, "spec_tint": 0.3}
        ))

    y_floor = float(min(h_min[1], e_min[1]))
    shape_blocks.append(make_ground_plane(
        y_floor,
        color0=[0.09, 0.08, 0.075],
        roughness=0.25,
        metallic=0.1,
        clearcoat=0.45,
    ))

    tnki = f"""# Poly Haven CC0 Scene: Sculpted Horse Statue & Carved Rosewood Elephant
name = "Sculpted Horse & Carved Elephant"

[sampler]
type = "independent"
samples_per_pixel = 512
samples_per_progression = 32

[integrator]
type = "path"
max_depth = 8

[sensor]
type = "thinlens"
fov = 45.0
aperture = 0.0012
focus_dist = 0.65
to_world = [
  {{ type = "lookat", origin = [0.06, 0.21, 0.64], target = [0.01, 0.095, 0.01], up = [0.0, 1.0, 0.0] }},
]

[sensor.film]
width = 1024
height = 576

[accel]
type = "bvh"

{chr(10).join(shape_blocks)}

[[emitter]]
type = "environment"
filename = "{hdri_rel}"
scale = 1.2
to_world = [
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = 95.0 }},
]
"""
    (scene_dir / "sculpted_statues.tnki").write_text(tnki, encoding="utf-8")


if __name__ == "__main__":
    hdri_studio = download_polyhaven_hdri("brown_photostudio_02", res="2k")
    build_chess_scene(hdri_studio)
    build_camera_scene(hdri_studio)
    build_lantern_goblets_scene(hdri_studio)
    build_tea_set_scene(hdri_studio)
    build_marble_bust_scene(hdri_studio)
    build_treasure_chest_scene(hdri_studio)
    build_retro_walkman_scene(hdri_studio)
    build_sculpted_statues_scene(hdri_studio)
    print("\nAll 8 Poly Haven CC0 scenes exported successfully!")
