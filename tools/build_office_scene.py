#!/usr/bin/env python3
"""
Builds a full-scale architectural 'Architect & Collector's Office' scene
(data/scenes/polyhaven/vintage_office/vintage_office.tnki) in Taranaki (.tnki)
format using 22+ CC0 3D models and 2K PBR architectural textures from Poly Haven.
"""

import json
import math
from pathlib import Path
import numpy as np

from tools.port_polyhaven_scenes import (
    ROOT,
    SCENES_ROOT,
    fetch_json,
    download_file,
    download_polyhaven_hdri,
    read_accessor,
    node_local_matrix,
    format_principled_shape,
)


def download_polyhaven_pbr_texture(tex_id: str, scene_dir: Path, res: str = "2k") -> dict:
    """Downloads Diffuse, nor_gl, and arm/Rough 2K maps for a Poly Haven PBR texture (using local disk cache first)."""
    tex_dir = scene_dir / "textures"
    tex_dir.mkdir(parents=True, exist_ok=True)

    f_diff = f"{tex_id}_diff_{res}.jpg"
    f_nor = f"{tex_id}_nor_gl_{res}.jpg"
    f_arm = f"{tex_id}_arm_{res}.jpg"
    f_rough = f"{tex_id}_rough_{res}.jpg"

    if (tex_dir / f_diff).exists() and (tex_dir / f_nor).exists() and ((tex_dir / f_arm).exists() or (tex_dir / f_rough).exists()):
        return {
            "diff": f"textures/{f_diff}",
            "nor": f"textures/{f_nor}",
            "arm": f"textures/{f_arm}" if (tex_dir / f_arm).exists() else None,
            "rough": f"textures/{f_rough}" if (tex_dir / f_rough).exists() else None,
        }

    info = fetch_json(f"https://api.polyhaven.com/files/{tex_id}")
    out = {"diff": None, "nor": None, "arm": None, "rough": None}

    if "Diffuse" in info and res in info["Diffuse"] and "jpg" in info["Diffuse"][res]:
        url = info["Diffuse"][res]["jpg"]["url"]
        fname = f"{tex_id}_diff_{res}.jpg"
        download_file(url, tex_dir / fname)
        out["diff"] = f"textures/{fname}"

    if "nor_gl" in info and res in info["nor_gl"] and "jpg" in info["nor_gl"][res]:
        url = info["nor_gl"][res]["jpg"]["url"]
        fname = f"{tex_id}_nor_gl_{res}.jpg"
        download_file(url, tex_dir / fname)
        out["nor"] = f"textures/{fname}"

    if "arm" in info and res in info["arm"] and "jpg" in info["arm"][res]:
        url = info["arm"][res]["jpg"]["url"]
        fname = f"{tex_id}_arm_{res}.jpg"
        download_file(url, tex_dir / fname)
        out["arm"] = f"textures/{fname}"
    elif "Rough" in info and res in info["Rough"] and "jpg" in info["Rough"][res]:
        url = info["Rough"][res]["jpg"]["url"]
        fname = f"{tex_id}_rough_{res}.jpg"
        download_file(url, tex_dir / fname)
        out["rough"] = f"textures/{fname}"

    return out


def make_quad_obj(
    meshes_dir: Path,
    name: str,
    v0: list,
    v1: list,
    v2: list,
    v3: list,
    normal: list,
    uv_scale: tuple = (1.0, 1.0),
) -> str:
    """Writes a two-triangle quad .obj with tiled UVs and explicit normal."""
    meshes_dir.mkdir(parents=True, exist_ok=True)
    obj_path = meshes_dir / f"{name}.obj"
    su, sv = uv_scale
    n = normal
    content = f"""# Architectural quad {name}
o {name}
v {v0[0]:.6f} {v0[1]:.6f} {v0[2]:.6f}
v {v1[0]:.6f} {v1[1]:.6f} {v1[2]:.6f}
v {v2[0]:.6f} {v2[1]:.6f} {v2[2]:.6f}
v {v3[0]:.6f} {v3[1]:.6f} {v3[2]:.6f}
vt 0.000000 0.000000
vt {su:.6f} 0.000000
vt {su:.6f} {sv:.6f}
vt 0.000000 {sv:.6f}
vn {n[0]:.6f} {n[1]:.6f} {n[2]:.6f}
f 1/1/1 2/2/1 3/3/1
f 1/1/1 3/3/1 4/4/1
"""
    obj_path.write_text(content, encoding="utf-8")
    return f"meshes/{name}.obj"


def load_raw_gltf_geoms(asset_id: str, scene_dir: Path, res: str = "1k"):
    """Downloads a Poly Haven glTF model (or uses cached local files) and returns its raw geometry in asset-local coordinates."""
    gltf_path = scene_dir / f"{asset_id}_{res}.gltf"
    if not gltf_path.exists():
        # Check if another resolution is already cached locally
        cached = sorted(scene_dir.glob(f"{asset_id}_*.gltf"))
        if cached:
            gltf_path = cached[0]

    need_download = not gltf_path.exists()
    if not need_download:
        gltf_tmp = json.loads(gltf_path.read_text(encoding="utf-8"))
        bin_uri_tmp = gltf_tmp["buffers"][0]["uri"]
        if not (scene_dir / bin_uri_tmp).exists():
            need_download = True
        for img in gltf_tmp.get("images", []):
            if "uri" in img and not (scene_dir / img["uri"]).exists():
                need_download = True

    if need_download:
        info = fetch_json(f"https://api.polyhaven.com/files/{asset_id}")
        if res not in info["gltf"]:
            res = next(iter(info["gltf"].keys()))
        gltf_entry = info["gltf"][res]["gltf"]
        gltf_url = gltf_entry["url"]
        gltf_path = scene_dir / f"{asset_id}_{res}.gltf"
        download_file(gltf_url, gltf_path)

        for rel_path, file_meta in gltf_entry.get("include", {}).items():
            inc_dest = scene_dir / rel_path
            download_file(file_meta["url"], inc_dest)

    gltf = json.loads(gltf_path.read_text(encoding="utf-8"))
    bin_uri = gltf["buffers"][0]["uri"]
    bin_data = (scene_dir / bin_uri).read_bytes()

    nodes = gltf.get("nodes", [])
    meshes = gltf.get("meshes", [])
    scenes = gltf.get("scenes", [{"nodes": list(range(len(nodes)))}])
    root_nodes = scenes[0].get("nodes", list(range(len(nodes))))

    mat_geoms = {}
    bbox_min = np.array([1e9, 1e9, 1e9], dtype=np.float64)
    bbox_max = np.array([-1e9, -1e9, -1e9], dtype=np.float64)

    def visit(node_idx: int, parent_mat: np.ndarray):
        nonlocal bbox_min, bbox_max
        nd = nodes[node_idx]
        local_mat = node_local_matrix(nd)
        world_mat = parent_mat @ local_mat
        normal_mat = np.linalg.inv(world_mat[:3, :3]).T

        if "mesh" in nd:
            m = meshes[nd["mesh"]]
            for prim in m.get("primitives", []):
                if prim.get("mode", 4) != 4:
                    continue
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

    eye = np.eye(4, dtype=np.float64)
    for r in root_nodes:
        visit(r, eye)

    return gltf, mat_geoms, bbox_min, bbox_max


def place_asset(
    asset_id: str,
    scene_dir: Path,
    pos: tuple,
    rot_y_deg: float = 0.0,
    rot_x_deg: float = 0.0,
    scale: float = 1.0,
    res: str = "1k",
    instance_name: str = None,
    align_y: str = "bottom",
    align_xz: str = "center",
):
    """
    Normalizes an asset's local anchor (bottom/center) and places it at `pos = (x, y, z)`
    with Y-rotation `rot_y_deg`, optional X-tilt `rot_x_deg`, and uniform `scale`.
    """
    gltf, mat_geoms, raw_min, raw_max = load_raw_gltf_geoms(asset_id, scene_dir, res=res)
    inst = instance_name or asset_id

    if align_xz == "center":
        cx = 0.5 * (raw_min[0] + raw_max[0])
        cz = 0.5 * (raw_min[2] + raw_max[2])
    elif align_xz == "back_z":
        cx = 0.5 * (raw_min[0] + raw_max[0])
        cz = raw_min[2]
    else:
        cx, cz = 0.0, 0.0

    if align_y == "bottom":
        cy = raw_min[1]
    elif align_y == "center":
        cy = 0.5 * (raw_min[1] + raw_max[1])
    else:
        cy = 0.0

    # Transform: T(pos) * R_y(rot_y_deg) * R_x(rot_x_deg) * S(scale) * T(-cx, -cy, -cz)
    ang = math.radians(rot_y_deg)
    c, s = math.cos(ang), math.sin(ang)
    ax = math.radians(rot_x_deg)
    cx_r, sx_r = math.cos(ax), math.sin(ax)

    T_neg = np.array([
        [1.0, 0.0, 0.0, -cx],
        [0.0, 1.0, 0.0, -cy],
        [0.0, 0.0, 1.0, -cz],
        [0.0, 0.0, 0.0, 1.0],
    ], dtype=np.float64)

    RX = np.array([
        [1.0,  0.0,   0.0,  0.0],
        [0.0, cx_r, -sx_r,  0.0],
        [0.0, sx_r,  cx_r,  0.0],
        [0.0,  0.0,   0.0,  1.0],
    ], dtype=np.float64)

    SR = np.array([
        [ scale * c, 0.0, scale * s, pos[0]],
        [ 0.0,       scale, 0.0,     pos[1]],
        [-scale * s, 0.0, scale * c, pos[2]],
        [ 0.0,       0.0, 0.0,       1.0],
    ], dtype=np.float64)

    M = SR @ RX @ T_neg
    N_mat = np.linalg.inv(M[:3, :3]).T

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

    w_min = np.array([1e9, 1e9, 1e9], dtype=np.float64)
    w_max = np.array([-1e9, -1e9, -1e9], dtype=np.float64)
    exported_parts = []

    for mat_idx, chunks in mat_geoms.items():
        mat = materials[mat_idx] if mat_idx < len(materials) else {"name": f"mat_{mat_idx}"}
        mat_name = mat.get("name", f"mat_{mat_idx}")
        obj_name = f"{inst}_{mat_name}.obj"
        obj_path = meshes_dir / obj_name

        lines = [f"# {inst} ({asset_id})\n", f"o {inst}_{mat_name}\n"]
        v_off = 1
        for pos_l, nrm_l, uv, idx_arr in chunks:
            ones = np.ones((pos_l.shape[0], 1), dtype=np.float64)
            pos_w = (M @ np.hstack([pos_l, ones]).T).T[:, :3]
            w_min = np.minimum(w_min, pos_w.min(axis=0))
            w_max = np.maximum(w_max, pos_w.max(axis=0))

            for v in pos_w:
                lines.append(f"v {v[0]:.6f} {v[1]:.6f} {v[2]:.6f}\n")
            if uv is not None:
                for t in uv:
                    lines.append(f"vt {t[0]:.6f} {t[1]:.6f}\n")
            if nrm_l is not None:
                nrm_w = (N_mat @ nrm_l.T).T
                norms = np.linalg.norm(nrm_w, axis=1, keepdims=True)
                nrm_w = nrm_w / np.maximum(norms, 1e-12)
                for n in nrm_w:
                    lines.append(f"vn {n[0]:.6f} {n[1]:.6f} {n[2]:.6f}\n")

            has_uv = uv is not None
            has_n = nrm_l is not None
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
            v_off += pos_l.shape[0]

        obj_path.write_text("".join(lines), encoding="utf-8")

        pbr = mat.get("pbrMetallicRoughness", {})
        diff_uri = tex_uri(pbr.get("baseColorTexture"))
        mr_uri = tex_uri(pbr.get("metallicRoughnessTexture"))
        nor_uri = tex_uri(mat.get("normalTexture"))
        base_factor = pbr.get("baseColorFactor", [0.8, 0.8, 0.8, 1.0])[:3]
        rough_factor = float(pbr.get("roughnessFactor", 1.0))
        metal_factor = float(pbr.get("metallicFactor", 1.0))

        is_glass = (
            ("KHR_materials_transmission" in mat.get("extensions", {}) and diff_uri is None)
            or mat.get("alphaMode") == "BLEND"
            or "glass" in mat_name.lower()
            or mat_name.endswith("_lens")
        )

        exported_parts.append({
            "obj": f"meshes/{obj_name}",
            "mat_name": mat_name,
            "base_tex": diff_uri,
            "mr_tex": mr_uri,
            "norm_tex": nor_uri,
            "base_factor": base_factor,
            "roughness_factor": rough_factor,
            "metallic_factor": metal_factor,
            "is_glass": is_glass,
        })

    print(f"  Placed {inst:28s} -> BBox [{w_min[0]:6.3f}, {w_min[1]:6.3f}, {w_min[2]:6.3f}] .. [{w_max[0]:6.3f}, {w_max[1]:6.3f}, {w_max[2]:6.3f}]")
    return exported_parts, w_min, w_max


def build_vintage_office():
    print("\n=== Building Full Poly Haven CC0 Scene: Architect & Collector's Office ===")
    scene_dir = SCENES_ROOT / "vintage_office"
    scene_dir.mkdir(parents=True, exist_ok=True)
    meshes_dir = scene_dir / "meshes"

    hdri_rel = download_polyhaven_hdri("brown_photostudio_02", res="2k")

    # 1. Download 2K PBR architectural textures for room surfaces
    t_parquet = download_polyhaven_pbr_texture("herringbone_parquet", scene_dir, res="2k")
    t_plaster = download_polyhaven_pbr_texture("plastered_wall_04", scene_dir, res="2k")
    t_brick = download_polyhaven_pbr_texture("brick_wall_001", scene_dir, res="2k")
    t_wainscot = download_polyhaven_pbr_texture("wood_cabinet_worn_long", scene_dir, res="2k")
    t_rug = download_polyhaven_pbr_texture("poly_wool_herringbone", scene_dir, res="2k")

    shape_blocks = []

    def add_pbr_quad(name, v0, v1, v2, v3, normal, uv_scale, tex_dict, extra=None):
        mesh_rel = make_quad_obj(meshes_dir, name, v0, v1, v2, v3, normal, uv_scale)
        part = {
            "obj": mesh_rel,
            "mat_name": name,
            "base_tex": tex_dict.get("diff"),
            "mr_tex": tex_dict.get("arm") or tex_dict.get("rough"),
            "norm_tex": tex_dict.get("nor"),
            "base_factor": [0.8, 0.8, 0.8],
            "roughness_factor": 0.5,
            "metallic_factor": 0.0,
            "is_glass": False,
        }
        shape_blocks.append(format_principled_shape(part, extra or {}))

    # --- ROOM GEOMETRY ---
    # Floor (herringbone parquet, y = 0.0, x in [-3.2, 3.2], z in [-2.2, 3.6])
    add_pbr_quad(
        "room_parquet_floor",
        [-3.2, 0.0, 3.6], [3.2, 0.0, 3.6], [3.2, 0.0, -2.2], [-3.2, 0.0, -2.2],
        [0.0, 1.0, 0.0],
        uv_scale=(3.5, 3.2),
        tex_dict=t_parquet,
        extra={"clearcoat": 0.45, "clearcoat_gloss": 0.85},
    )

    # Woven Jacquard Area Rug under the desk & coffee table (y = 0.004, x in [-1.45, 1.55], z in [-0.95, 1.35])
    add_pbr_quad(
        "room_area_rug",
        [-1.45, 0.004, 1.35], [1.55, 0.004, 1.35], [1.55, 0.004, -0.95], [-1.45, 0.004, -0.95],
        [0.0, 1.0, 0.0],
        uv_scale=(3.0, 2.3),
        tex_dict=t_rug,
        extra={"sheen": 0.75, "sheen_tint": 0.4, "flatness": 0.35},
    )

    # Back Wall: Upper Plaster (z = -2.10, x in [-3.2, 3.2], y in [0.92, 3.2])
    add_pbr_quad(
        "room_back_wall_plaster",
        [-3.2, 0.92, -2.10], [3.2, 0.92, -2.10], [3.2, 3.20, -2.10], [-3.2, 3.20, -2.10],
        [0.0, 0.0, 1.0],
        uv_scale=(3.2, 1.2),
        tex_dict=t_plaster,
        extra={"flatness": 0.2},
    )

    # Back Wall: Dark Walnut Wainscoting (z = -2.085, x in [-3.2, 3.2], y in [0.0, 0.92])
    add_pbr_quad(
        "room_back_wall_wainscot",
        [-3.2, 0.0, -2.085], [3.2, 0.0, -2.085], [3.2, 0.92, -2.085], [-3.2, 0.92, -2.085],
        [0.0, 0.0, 1.0],
        uv_scale=(3.0, 1.0),
        tex_dict=t_wainscot,
        extra={"clearcoat": 0.35, "clearcoat_gloss": 0.82},
    )

    # Left Wall: Exposed Loft Brick Wall (x = -2.35, z in [-2.10, 3.60], y in [0.0, 3.20])
    add_pbr_quad(
        "room_left_brick_wall",
        [-2.35, 0.0, 3.60], [-2.35, 0.0, -2.10], [-2.35, 3.20, -2.10], [-2.35, 3.20, 3.60],
        [1.0, 0.0, 0.0],
        uv_scale=(2.8, 1.6),
        tex_dict=t_brick,
        extra={"flatness": 0.25},
    )

    # Right Wall: Window Wall Lower Wainscot Sill (x = 2.35, z in [-2.10, 3.60], y in [0.0, 0.65])
    add_pbr_quad(
        "room_right_wall_sill",
        [2.35, 0.0, -2.10], [2.35, 0.0, 3.60], [2.35, 0.65, 3.60], [2.35, 0.65, -2.10],
        [-1.0, 0.0, 0.0],
        uv_scale=(2.8, 0.7),
        tex_dict=t_wainscot,
        extra={"clearcoat": 0.35, "clearcoat_gloss": 0.82},
    )

    # Right Wall: Rear Pillar next to window (x = 2.35, z in [-2.10, -0.85], y in [0.65, 3.20])
    add_pbr_quad(
        "room_right_wall_pillar",
        [2.35, 0.65, -2.10], [2.35, 0.65, -0.85], [2.35, 3.20, -0.85], [2.35, 3.20, -2.10],
        [-1.0, 0.0, 0.0],
        uv_scale=(0.8, 1.5),
        tex_dict=t_plaster,
    )

    # --- FURNITURE & HERO PROPS ---
    def add_asset(asset_id, pos, rot_y_deg=0.0, rot_x_deg=0.0, scale=1.0, res="1k", instance_name=None, align_y="bottom", align_xz="center", extra=None):
        parts, _, _ = place_asset(
            asset_id, scene_dir, pos, rot_y_deg=rot_y_deg, rot_x_deg=rot_x_deg, scale=scale, res=res,
            instance_name=instance_name, align_y=align_y, align_xz=align_xz
        )
        for p in parts:
            shape_blocks.append(format_principled_shape(p, extra or {"clearcoat": 0.2, "clearcoat_gloss": 0.85}))

    # 1. Left Back Wall: Tall Worn Wooden Bookshelf + Shelf Props
    # Center at x = -1.55, z = -1.80 (rot_y = 0, scale = 1.0)
    add_asset("wooden_bookshelf_worn", (-1.55, 0.0, -1.80), rot_y_deg=0.0, scale=1.0, res="2k")
    # Shelf 3 (y = 0.654m): Vintage Radio Transceiver & Cassette Walkman
    add_asset("vintage_radio_transceiver", (-1.75, 0.654, -1.78), rot_y_deg=8.0, scale=0.68, res="1k")
    add_asset("cassette_player", (-1.22, 0.654, -1.76), rot_y_deg=-18.0, scale=1.15, res="1k")
    # Shelf 4 (y = 0.950m): Encyclopedia Set & Brass Goblets
    add_asset("book_encyclopedia_set_01", (-1.75, 0.950, -1.78), rot_y_deg=0.0, scale=0.92, res="1k", instance_name="books_shelf4")
    add_asset("brass_goblets", (-1.18, 0.950, -1.76), rot_y_deg=15.0, scale=0.82, res="1k")
    # Shelf 5 (y = 1.254m): Sculpted Marble Horse, Carved Rosewood Elephant & Second Encyclopedia Set
    add_asset("horse_statue_01", (-1.88, 1.254, -1.76), rot_y_deg=25.0, scale=1.25, res="1k", extra={"flatness": 0.25, "clearcoat": 0.45})
    add_asset("carved_wooden_elephant", (-1.60, 1.254, -1.75), rot_y_deg=-22.0, scale=1.55, res="1k", extra={"clearcoat": 0.6})
    add_asset("book_encyclopedia_set_01", (-1.22, 1.254, -1.78), rot_y_deg=0.0, scale=0.90, res="1k", instance_name="books_shelf5")
    # Shelf 6 (y = 1.649m): Antique Brass Lantern
    add_asset("Lantern_01", (-1.55, 1.649, -1.76), rot_y_deg=-20.0, scale=0.88, res="1k")

    # 2. Center Back Wall: Classic Console Table + Marble Bust + Mantel Clock + Chess Set
    add_asset("ClassicConsole_01", (0.02, 0.0, -1.76), rot_y_deg=0.0, scale=1.0, res="2k", extra={"clearcoat": 0.4, "clearcoat_gloss": 0.88})
    y_console = 0.9285
    add_asset("marble_bust_01", (-0.42, y_console, -1.76), rot_y_deg=20.0, scale=1.05, res="2k", extra={"flatness": 0.35, "sheen": 0.25, "clearcoat": 0.35})
    add_asset("mantel_clock_01", (0.04, y_console, -1.76), rot_y_deg=0.0, scale=1.35, res="1k", extra={"clearcoat": 0.5})
    add_asset("chess_set", (0.48, y_console, -1.74), rot_y_deg=12.0, scale=0.65, res="1k", extra={"clearcoat": 0.45})

    # Wall Decor above Console Table (z = -2.07)
    add_asset("ornate_mirror_01", (0.04, 1.40, -1.96), rot_y_deg=-14.0, rot_x_deg=6.0, scale=1.25, res="1k", align_xz="back_z")
    add_asset("wall_clock", (-0.65, 1.80, -2.08), rot_y_deg=0.0, scale=1.15, res="1k", align_xz="back_z")

    # 3. Right Back Corner: Tall Vintage Cabinet
    add_asset("vintage_cabinet_01", (1.48, 0.0, -1.42), rot_y_deg=-30.0, scale=0.78, res="2k", extra={"clearcoat": 0.35})

    # 4. Executive Chair behind Desk
    add_asset("modern_arm_chair_01", (-0.52, 0.0, -0.92), rot_y_deg=20.0, scale=0.95, res="2k", extra={"sheen": 0.3, "clearcoat": 0.25})

    # 5. Center-Left Hero Executive Desk (scale = 0.92 -> desktop height = 0.92 * 0.7863 = 0.7234m)
    desk_scale = 0.92
    y_desk = desk_scale * 0.7863
    add_asset("metal_office_desk", (-0.45, 0.0, -0.12), rot_y_deg=164.0, scale=desk_scale, res="2k", extra={"clearcoat": 0.3, "clearcoat_gloss": 0.85})

    # Desk Props (all sitting flush at y = y_desk = 0.7234m)
    add_asset("classic_laptop", (-0.45, y_desk, -0.18), rot_y_deg=-16.0, scale=0.52, res="2k", extra={"clearcoat": 0.35})
    add_asset("desk_lamp_arm_01", (-1.18, y_desk, -0.32), rot_y_deg=-125.0, scale=0.82, res="2k", align_y="origin", extra={"clearcoat": 0.4})
    add_asset("office_notepads", (-0.02, y_desk, -0.02), rot_y_deg=14.0, scale=0.45, res="1k")
    add_asset("round_spectacles", (0.04, y_desk + 0.011, 0.08), rot_y_deg=-35.0, scale=1.15, res="1k")
    add_asset("vintage_stapler", (0.20, y_desk, -0.14), rot_y_deg=-38.0, scale=1.05, res="1k")
    add_asset("alarm_clock_01", (0.26, y_desk, -0.28), rot_y_deg=-25.0, scale=1.15, res="1k")
    add_asset("Camera_01", (-0.82, y_desk, -0.06), rot_y_deg=32.0, scale=1.35, res="2k")
    add_asset("seadogs_compass", (-0.68, y_desk, 0.12), rot_y_deg=22.0, scale=1.25, res="1k")
    add_asset("potted_plant_04", (-1.05, y_desk, 0.08), rot_y_deg=0.0, scale=1.10, res="1k")

    # 6. Foreground Left: Iron-Bound Pirate Treasure Chest & Large Potted Floor Plant
    add_asset("treasure_chest", (-1.88, 0.0, -0.45), rot_y_deg=75.0, scale=0.78, res="2k", extra={"clearcoat": 0.25})
    add_asset("potted_plant_02", (-1.58, 0.0, 0.62), rot_y_deg=42.0, scale=1.05, res="2k")

    # 7. Foreground Right Reading & Tea Lounge: Upholstered ArmChair + Round Coffee Table + Porcelain Tea Set
    add_asset("ArmChair_01", (1.42, 0.0, 0.35), rot_y_deg=-62.0, scale=0.95, res="2k", extra={"sheen": 0.55, "sheen_tint": 0.3})
    ct_scale = 0.72
    y_coffee = ct_scale * 0.4895
    add_asset("coffee_table_round_01", (0.62, 0.0, 0.58), rot_y_deg=0.0, scale=ct_scale, res="2k", extra={"clearcoat": 0.5, "clearcoat_gloss": 0.9})
    add_asset("tea_set_01", (0.62, y_coffee, 0.58), rot_y_deg=35.0, scale=0.72, res="2k", extra={"clearcoat": 1.0, "clearcoat_gloss": 0.92})

    # --- SCENE TOML ---
    tnki = f"""# Poly Haven CC0 Full Scene: Architect & Collector's Office (22+ Poly Haven CC0 Models & 2K PBR Textures)
name = "Architect & Collector's Office"

[sampler]
type = "independent"
samples_per_pixel = 512
samples_per_progression = 32

[integrator]
type = "path"
max_depth = 8

[sensor]
type = "thinlens"
fov = 62.0
aperture = 0.002
focus_dist = 3.20
to_world = [
  {{ type = "lookat", origin = [0.52, 1.58, 3.15], target = [-0.18, 0.84, -0.45], up = [0.0, 1.0, 0.0] }},
]

[sensor.film]
width = 1024
height = 576

[accel]
type = "bvh"

{chr(10).join(shape_blocks)}

# Warm glowing bulb tucked inside the articulated desk lamp shade
[[accel.shapes]]
type = "sphere"
radius = 0.022
to_world = [
  {{ type = "translation", translate = [-1.04, 1.24, -0.22] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
    [accel.shapes.bsdf.reflectance]
    type = "constant"
    value = [1.0, 0.9, 0.7]
  [accel.shapes.emitter]
  type = "area"
    [accel.shapes.emitter.radiance]
    type = "constant"
    value = [28.0, 19.0, 10.0]

# Large warm architectural ceiling softbox/skylight for low-variance interior illumination
[[accel.shapes]]
type = "rectangle"
to_world = [
  {{ type = "scaling", scale = [1.8, 1.0, 1.5] }},
  {{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = 180.0 }},
  {{ type = "translation", translate = [-0.1, 3.25, 0.4] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
    [accel.shapes.bsdf.reflectance]
    type = "constant"
    value = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
    [accel.shapes.emitter.radiance]
    type = "constant"
    value = [3.6, 3.3, 2.9]

# Golden-hour window sunlight panel streaming in from the right window (+X)
[[accel.shapes]]
type = "rectangle"
to_world = [
  {{ type = "scaling", scale = [0.95, 1.0, 1.15] }},
  {{ type = "rotation", axis = [0.0, 0.0, 1.0], angle = 90.0 }},
  {{ type = "translation", translate = [2.45, 1.85, 0.45] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
    [accel.shapes.bsdf.reflectance]
    type = "constant"
    value = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
    [accel.shapes.emitter.radiance]
    type = "constant"
    value = [10.5, 8.6, 6.4]

[[emitter]]
type = "environment"
filename = "{hdri_rel}"
scale = 1.15
to_world = [
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = 110.0 }},
]
"""
    out_file = scene_dir / "vintage_office.tnki"
    out_file.write_text(tnki, encoding="utf-8")
    print(f"\nSuccessfully wrote {out_file.relative_to(ROOT)}!")


if __name__ == "__main__":
    build_vintage_office()
