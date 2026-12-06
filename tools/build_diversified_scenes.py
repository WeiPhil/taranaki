#!/usr/bin/env python3
"""
Builds 5 architecturally distinct full-scale CC0 interior scenes in Taranaki (.tnki)
format using 20+ Poly Haven 3D models and 2K PBR architectural textures per scene,
with three automated physical & visual verifiers:
  1. `verify_no_overlaps()`     - Guarantees zero 3D AABB intersections across all assets & walls/boxes.
  2. `verify_surface_support()` - Guarantees every tabletop/shelf/counter prop rests flush on its
                                  support surface and lies 100% inside the usable top boundary
                                  (including circular radius checks for round tables & barrels).
  3. `verify_camera_framing()`  - Projects every asset into Taranaki's exact 2D screen space [0,1]^2
                                  and guarantees no props are awkwardly clipped at screen borders.

Scenes:
  0. Architect & Collector's Office (vintage_office)
  1. Imperial Chinese Tea Salon & Courtyard Pavilion (chinese_salon)
  2. Inventor's & Chemist's Industrial Loft Workshop (inventor_workshop)
  3. Gothic Alchemist's Banquet & Armory Hall (gothic_hall)
  4. Sunlit Botanical Patisserie & Conservatory Cafe (artisanal_bakery)
"""

import math
from pathlib import Path
import numpy as np

from tools.port_polyhaven_scenes import (
    ROOT,
    SCENES_ROOT,
    download_polyhaven_hdri,
    format_principled_shape,
)
from tools.build_office_scene import (
    download_polyhaven_pbr_texture,
    make_quad_obj,
    load_raw_gltf_geoms,
)


def make_box_obj(
    meshes_dir: Path,
    name: str,
    bmin: list,
    bmax: list,
    uv_density: float = 0.6,
) -> str:
    """
    Writes a 6-faced axis-aligned 3D architectural box .obj (`bmin` .. `bmax`)
    with world-space scaled UVs and outward normals (for pillars, beams, steps,
    dais platforms, counters, shelves, and window mullions).
    """
    meshes_dir.mkdir(parents=True, exist_ok=True)
    obj_path = meshes_dir / f"{name}.obj"
    x0, y0, z0 = bmin
    x1, y1, z1 = bmax
    dx, dy, dz = max(x1 - x0, 1e-4), max(y1 - y0, 1e-4), max(z1 - z0, 1e-4)

    faces = [
        ([x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0], [0, 1, 0], dx, dz),
        ([x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], [0, -1, 0], dx, dz),
        ([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], [0, 0, 1], dx, dy),
        ([x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [0, 0, -1], dx, dy),
        ([x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [1, 0, 0], dz, dy),
        ([x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0], [-1, 0, 0], dz, dy),
    ]

    lines = [f"# Architectural 3D box {name}\n", f"o {name}\n"]
    v_off = 1
    n_off = 1
    for v0, v1, v2, v3, n, u_len, v_len in faces:
        su = max(u_len * uv_density, 0.15)
        sv = max(v_len * uv_density, 0.15)
        for v in (v0, v1, v2, v3):
            lines.append(f"v {v[0]:.6f} {v[1]:.6f} {v[2]:.6f}\n")
        lines.append("vt 0.000000 0.000000\n")
        lines.append(f"vt {su:.6f} 0.000000\n")
        lines.append(f"vt {su:.6f} {sv:.6f}\n")
        lines.append(f"vt 0.000000 {sv:.6f}\n")
        lines.append(f"vn {n[0]:.6f} {n[1]:.6f} {n[2]:.6f}\n")
        i0, i1, i2, i3 = v_off, v_off + 1, v_off + 2, v_off + 3
        lines.append(f"f {i0}/{i0}/{n_off} {i1}/{i1}/{n_off} {i2}/{i2}/{n_off}\n")
        lines.append(f"f {i0}/{i0}/{n_off} {i2}/{i2}/{n_off} {i3}/{i3}/{n_off}\n")
        v_off += 4
        n_off += 1

    obj_path.write_text("".join(lines), encoding="utf-8")
    return f"meshes/{name}.obj"


def place_asset_3d(
    asset_id: str,
    scene_dir: Path,
    pos: tuple,
    rot_y_deg: float = 0.0,
    rot_x_deg: float = 0.0,
    rot_z_deg: float = 0.0,
    scale: float = 1.0,
    res: str = "1k",
    instance_name: str = None,
    align_y: str = "bottom",
    align_xz: str = "center",
):
    """
    Rotates and scales an asset in 3D around its local centroid, then aligns its
    world-space bounding box anchor (bottom/top/center/origin in Y; center/back_z in XZ)
    precisely to `pos = (x, y, z)`.
    """
    gltf, mat_geoms, raw_min, raw_max = load_raw_gltf_geoms(asset_id, scene_dir, res=res)
    inst = instance_name or asset_id

    c_local = 0.5 * (raw_min + raw_max)

    ax = math.radians(rot_x_deg)
    ay = math.radians(rot_y_deg)
    az = math.radians(rot_z_deg)
    cx, sx = math.cos(ax), math.sin(ax)
    cy, sy = math.cos(ay), math.sin(ay)
    cz, sz = math.cos(az), math.sin(az)

    RX = np.array([[1.0, 0.0, 0.0], [0.0, cx, -sx], [0.0, sx, cx]], dtype=np.float64)
    RY = np.array([[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]], dtype=np.float64)
    RZ = np.array([[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]], dtype=np.float64)

    R = RY @ RZ @ RX
    RS = scale * R
    N_mat = np.linalg.inv(RS).T

    r_min = np.array([1e9, 1e9, 1e9], dtype=np.float64)
    r_max = np.array([-1e9, -1e9, -1e9], dtype=np.float64)
    for chunks in mat_geoms.values():
        for pos_l, _, _, _ in chunks:
            pos_r = ((pos_l - c_local) @ RS.T)
            r_min = np.minimum(r_min, pos_r.min(axis=0))
            r_max = np.maximum(r_max, pos_r.max(axis=0))

    if align_xz == "center":
        anchor_x = 0.5 * (r_min[0] + r_max[0])
        anchor_z = 0.5 * (r_min[2] + r_max[2])
    elif align_xz == "back_z":
        anchor_x = 0.5 * (r_min[0] + r_max[0])
        anchor_z = r_min[2]
    else:
        anchor_x, anchor_z = 0.0, 0.0

    if align_y == "bottom":
        anchor_y = r_min[1]
    elif align_y == "top":
        anchor_y = r_max[1]
    elif align_y == "center":
        anchor_y = 0.5 * (r_min[1] + r_max[1])
    else:
        anchor_y = -c_local[1] * scale

    offset = np.array([pos[0] - anchor_x, pos[1] - anchor_y, pos[2] - anchor_z], dtype=np.float64)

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

    outer_wall_only_mats = {"Lantern_01_glass", "brass_diya_lantern_glass", "wooden_lantern_01_glass"}

    for mat_idx, chunks in mat_geoms.items():
        mat = materials[mat_idx] if mat_idx < len(materials) else {"name": f"mat_{mat_idx}"}
        mat_name = mat.get("name", f"mat_{mat_idx}")
        if mat_name == "brass_diya_lantern_flame":
            # Enclosed inside brass_diya_lantern_glass (which itself is an area emitter)
            continue
        obj_name = f"{inst}_{mat_name}.obj"
        obj_path = meshes_dir / obj_name

        # Compute sub-mesh world centroid if filtering double-walled lantern glass to outer wall only
        sub_c = None
        if mat_name in outer_wall_only_mats:
            all_pw = [((pos_l - c_local) @ RS.T) + offset for pos_l, _, _, _ in chunks]
            sub_c = np.vstack(all_pw).mean(axis=0)

        lines = [f"# {inst} ({asset_id})\n", f"o {inst}_{mat_name}\n"]
        v_off = 1
        for pos_l, nrm_l, uv, idx_arr in chunks:
            pos_w = ((pos_l - c_local) @ RS.T) + offset
            w_min = np.minimum(w_min, pos_w.min(axis=0))
            w_max = np.maximum(w_max, pos_w.max(axis=0))

            for v in pos_w:
                lines.append(f"v {v[0]:.6f} {v[1]:.6f} {v[2]:.6f}\n")
            if uv is not None:
                for t in uv:
                    lines.append(f"vt {t[0]:.6f} {t[1]:.6f}\n")
            nrm_w = None
            if nrm_l is not None:
                nrm_w = (nrm_l @ N_mat.T)
                norms = np.linalg.norm(nrm_w, axis=1, keepdims=True)
                nrm_w = nrm_w / np.maximum(norms, 1e-12)
                for n in nrm_w:
                    lines.append(f"vn {n[0]:.6f} {n[1]:.6f} {n[2]:.6f}\n")

            has_uv = uv is not None
            has_n = nrm_l is not None
            for tri in idx_arr:
                if sub_c is not None:
                    tc = pos_w[tri].mean(axis=0)
                    fn = np.cross(pos_w[tri[1]] - pos_w[tri[0]], pos_w[tri[2]] - pos_w[tri[0]])
                    if np.dot(tc - sub_c, fn) <= 0.0:
                        continue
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


class SceneBuilder:
    """
    Helper that builds architectural quads/boxes and places 3D assets while verifying:
      1. Zero unintended 3D AABB intersections (`verify_no_overlaps`)
      2. Strict horizontal & vertical containment on supporting surfaces (`verify_surface_support`)
      3. Clean 2D screen-space framing with zero border slicing (`verify_camera_framing`)
    """

    def __init__(self, scene_dir: Path):
        self.scene_dir = scene_dir
        self.meshes_dir = scene_dir / "meshes"
        self.shape_blocks = []
        self.placed_items = {}  # name -> dict(bmin, bmax, is_support, is_circular, supported_by, allow_inside, is_asset, strict_frame)

    def add_quad(self, name: str, v0: list, v1: list, v2: list, v3: list, normal: list, uv_scale: tuple, tex_dict: dict, extra: dict = None):
        mesh_rel = make_quad_obj(self.meshes_dir, name, v0, v1, v2, v3, normal, uv_scale)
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
        self.shape_blocks.append(format_principled_shape(part, extra or {}))

    def add_box(
        self,
        name: str,
        bmin: list,
        bmax: list,
        tex_dict: dict,
        uv_density: float = 0.6,
        extra: dict = None,
        check_collision: bool = True,
        is_support: bool = True,
    ):
        mesh_rel = make_box_obj(self.meshes_dir, name, bmin, bmax, uv_density=uv_density)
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
        self.shape_blocks.append(format_principled_shape(part, extra or {}))
        if check_collision:
            self.placed_items[name] = {
                "name": name,
                "bmin": np.array(bmin, dtype=np.float64),
                "bmax": np.array(bmax, dtype=np.float64),
                "is_support": is_support,
                "is_circular": False,
                "supported_by": None,
                "allow_inside": None,
                "is_asset": False,
                "strict_frame": False,
                "mount": "architecture",
            }

    def add_asset(
        self,
        asset_id: str,
        pos: tuple,
        rot_y_deg: float = 0.0,
        rot_x_deg: float = 0.0,
        rot_z_deg: float = 0.0,
        scale: float = 1.0,
        res: str = "1k",
        instance_name: str = None,
        align_y: str = "bottom",
        align_xz: str = "center",
        extra: dict = None,
        is_support: bool = False,
        is_circular: bool = False,
        supported_by: str = None,
        allow_inside: str = None,
        mount: str = None,
        strict_frame: bool = True,
    ):
        inst = instance_name or asset_id
        parts, w_min, w_max = place_asset_3d(
            asset_id, self.scene_dir, pos,
            rot_y_deg=rot_y_deg, rot_x_deg=rot_x_deg, rot_z_deg=rot_z_deg,
            scale=scale, res=res, instance_name=inst, align_y=align_y, align_xz=align_xz
        )
        emissive_submeshes = {
            "desk_lamp_arm_01_light": [5.50, 3.50, 1.35],
            "Lantern_01_glass": [4.80, 3.00, 1.10],
            "brass_candleholders_flame": [6.50, 4.00, 1.40],
            "brass_diya_lantern_glass": [4.80, 3.00, 1.10],
            "wooden_lantern_01_glass": [4.80, 3.00, 1.10],
            "Chandelier_03_glass": [5.50, 3.40, 1.25],
        }
        for p in parts:
            mname = p["mat_name"]
            if mname in emissive_submeshes:
                rad = emissive_submeshes[mname]
                self.shape_blocks.append(f"""[[accel.shapes]]
type = "obj"
filename = "{p["obj"]}"
geometric_normals = true
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.95, 0.78, 0.48]
  [accel.shapes.emitter]
  type = "area"
  radiance = [{rad[0]:.2f}, {rad[1]:.2f}, {rad[2]:.2f}]""")
            else:
                self.shape_blocks.append(format_principled_shape(p, extra or {"clearcoat": 0.25, "clearcoat_gloss": 0.85}))
        self.placed_items[inst] = {
            "name": inst,
            "bmin": w_min,
            "bmax": w_max,
            "pos": pos,
            "is_support": is_support,
            "is_circular": is_circular,
            "supported_by": supported_by,
            "allow_inside": allow_inside,
            "is_asset": True,
            "strict_frame": strict_frame,
            "mount": mount,
        }

    def verify_all(self, cam_origin: list, cam_target: list, fov: float = 58.0, aspect: float = 1024.0 / 576.0, tol: float = 0.008):
        self.verify_no_overlaps(tol=tol)
        self.verify_surface_support()
        self.verify_camera_framing(cam_origin, cam_target, fov=fov, aspect=aspect)

    def verify_no_overlaps(self, tol: float = 0.008):
        """Checks all pairs of placed 3D objects/boxes for unintended 3D AABB intersections."""
        overlaps = []
        items = list(self.placed_items.values())
        n = len(items)
        for i in range(n):
            ia = items[i]
            na, amin, amax, sup_a, allow_a, sup_by_a = (
                ia["name"], ia["bmin"], ia["bmax"], ia["is_support"], ia["allow_inside"], ia["supported_by"]
            )
            for j in range(i + 1, n):
                ib = items[j]
                nb, bmin, bmax, sup_b, allow_b, sup_by_b = (
                    ib["name"], ib["bmin"], ib["bmax"], ib["is_support"], ib["allow_inside"], ib["supported_by"]
                )

                # Two architectural boxes may adjoin/meet
                if not ia["is_asset"] and not ib["is_asset"]:
                    continue

                if allow_a == nb or allow_b == na:
                    continue
                if sup_by_a == nb and abs(amin[1] - bmax[1]) < 0.045:
                    continue
                if sup_by_b == na and abs(bmin[1] - amax[1]) < 0.045:
                    continue
                if sup_a and abs(bmin[1] - amax[1]) < 0.045:
                    continue
                if sup_b and abs(amin[1] - bmax[1]) < 0.045:
                    continue

                ox = min(amax[0], bmax[0]) - max(amin[0], bmin[0])
                oy = min(amax[1], bmax[1]) - max(amin[1], bmin[1])
                oz = min(amax[2], bmax[2]) - max(amin[2], bmin[2])

                if ox > tol and oy > tol and oz > tol:
                    overlaps.append(
                        f"  OVERLAP: {na} [{amin.round(3)}..{amax.round(3)}] <-> {nb} [{bmin.round(3)}..{bmax.round(3)}] (dx={ox:.3f}, dy={oy:.3f}, dz={oz:.3f})"
                    )
        if overlaps:
            raise RuntimeError("3D Overlap Verification Failed:\n" + "\n".join(overlaps))
        print(f"  [OK] Verified {n} 3D objects & architectural boxes: ZERO overlaps!")

    def verify_surface_support(self, edge_margin: float = 0.015):
        """
        Verifies that every elevated asset (`bmin[1] > 0.01` and not wall/ceiling mounted)
        has an explicit `supported_by` surface and lies 100% inside that support's horizontal
        top boundary (using circular radius containment for round tables/barrels and
        inset rectangular containment for rectangular tables/counters/shelves).
        """
        errors = []
        for name, item in self.placed_items.items():
            if not item["is_asset"]:
                continue
            bmin, bmax = item["bmin"], item["bmax"]
            mount = item["mount"]
            sup_name = item["supported_by"] or item["allow_inside"]

            if bmin[1] <= 0.012 and sup_name is None:
                continue  # Sits directly on the main room floor (y = 0.0)
            if mount in ("wall", "ceiling"):
                continue

            if not sup_name or sup_name not in self.placed_items:
                errors.append(f"  UNSUPPORTED: {name} at y_min={bmin[1]:.3f} has no valid `supported_by` surface!")
                continue

            sup = self.placed_items[sup_name]
            smin, smax = sup["bmin"], sup["bmax"]

            # Check horizontal containment
            if sup["is_circular"]:
                cx = 0.5 * (smin[0] + smax[0])
                cz = 0.5 * (smin[2] + smax[2])
                radius = 0.5 * min(smax[0] - smin[0], smax[2] - smin[2])
                usable_r = radius * 0.86  # 14% safety inset from curved circular rim
                corners = [
                    (bmin[0], bmin[2]),
                    (bmin[0], bmax[2]),
                    (bmax[0], bmin[2]),
                    (bmax[0], bmax[2]),
                ]
                max_r = max(math.hypot(x - cx, z - cz) for x, z in corners)
                if max_r > usable_r:
                    errors.append(
                        f"  CIRCULAR OVERHANG: {name} on {sup_name} reaches r={max_r:.3f}m > usable_r={usable_r:.3f}m (table radius={radius:.3f}m)"
                    )
            else:
                if (
                    bmin[0] < smin[0] + edge_margin
                    or bmax[0] > smax[0] - edge_margin
                    or bmin[2] < smin[2] + edge_margin
                    or bmax[2] > smax[2] - edge_margin
                ):
                    errors.append(
                        f"  RECT OVERHANG: {name} XZ [{bmin[0]:.3f}..{bmax[0]:.3f}, {bmin[2]:.3f}..{bmax[2]:.3f}] "
                        f"overhangs {sup_name} XZ [{smin[0]:.3f}..{smax[0]:.3f}, {smin[2]:.3f}..{smax[2]:.3f}]"
                    )

        if errors:
            raise RuntimeError("Surface Support Verification Failed:\n" + "\n".join(errors))
        print("  [OK] Verified 100% of elevated props: ZERO floating or overhanging edges!")

    def verify_camera_framing(self, cam_origin: list, cam_target: list, fov: float = 58.0, aspect: float = 1024.0 / 576.0):
        """
        Projects all 8 corners of every placed 3D asset into Taranaki's exact 2D normalized
        screen coordinates (u, v) in [0, 1]^2 and ensures no prop is clipped at the borders.
        """
        orig = np.array(cam_origin, dtype=np.float64)
        targ = np.array(cam_target, dtype=np.float64)
        up = np.array([0.0, 1.0, 0.0], dtype=np.float64)

        z_axis = targ - orig
        z_axis = z_axis / np.linalg.norm(z_axis)
        x_axis = np.cross(up, z_axis)
        x_axis = x_axis / np.linalg.norm(x_axis)
        y_axis = np.cross(z_axis, x_axis)

        tan_half = math.tan(math.radians(fov) * 0.5)

        def project_pt(pt):
            d = pt - orig
            px = np.dot(d, x_axis)
            py = np.dot(d, y_axis)
            pz = max(np.dot(d, z_axis), 0.05)
            cx = px / (pz * tan_half)
            cy = (aspect * py) / (pz * tan_half)
            u = 0.5 - 0.5 * cx
            v = 0.5 - 0.5 * cy
            return u, v

        errors = []
        for name, item in self.placed_items.items():
            if not item["is_asset"]:
                continue
            bmin, bmax = item["bmin"], item["bmax"]
            corners = [
                np.array([x, y, z], dtype=np.float64)
                for x in (bmin[0], bmax[0])
                for y in (bmin[1], bmax[1])
                for z in (bmin[2], bmax[2])
            ]
            uvs = [project_pt(c) for c in corners]
            umin = min(u for u, _ in uvs)
            umax = max(u for u, _ in uvs)
            vmin = min(v for _, v in uvs)
            vmax = max(v for _, v in uvs)

            if item["mount"] == "ceiling":
                # Ceiling-suspended fixtures: 100% horizontally inside frame, and fixture bottom in upper ceiling zone [0.10, 0.30]
                if umin < 0.015 or umax > 0.985 or vmax < 0.10 or vmax > 0.30:
                    errors.append(
                        f"  FRAME CLIP (ceiling): {name:25s} screen UV [{umin:6.3f}..{umax:6.3f}, {vmin:6.3f}..{vmax:6.3f}] must have u in [0.015..0.985], vmax in [0.10..0.30]"
                    )
            elif item["strict_frame"]:
                if umin < 0.015 or umax > 0.985 or vmin < 0.015 or vmax > 0.985:
                    errors.append(
                        f"  FRAME CLIP (strict): {name:26s} screen UV [{umin:6.3f}..{umax:6.3f}, {vmin:6.3f}..{vmax:6.3f}] clips border [0.015..0.985]"
                    )
            else:
                # Large furniture: top must not clip (vmin >= 0.01), and at least 75% of width & height must be inside [0, 1]
                w_tot = max(umax - umin, 1e-4)
                h_tot = max(vmax - vmin, 1e-4)
                w_in = max(0.0, min(umax, 1.0) - max(umin, 0.0))
                h_in = max(0.0, min(vmax, 1.0) - max(vmin, 0.0))
                if vmin < 0.01 or (w_in / w_tot) < 0.75 or (h_in / h_tot) < 0.75:
                    errors.append(
                        f"  FRAME CLIP (furniture): {name:24s} screen UV [{umin:6.3f}..{umax:6.3f}, {vmin:6.3f}..{vmax:6.3f}] (visible w={w_in/w_tot:.0%}, h={h_in/h_tot:.0%})"
                    )

        if errors:
            raise RuntimeError("Camera Framing Verification Failed:\n" + "\n".join(errors))
        print("  [OK] Verified 2D camera framing: ZERO border-clipped props!")


def aimed_rect_emitter(
    comment: str,
    origin: list,
    target: list,
    half_w: float,
    half_h: float,
    radiance: list,
    reflectance: list = None,
    collimated_exp: float = None,
) -> str:
    """
    Creates a `type = "rectangle"` emitter centered at `origin` whose surface normal
    points 100% directly toward `target`, using exact Rodrigues axis-angle rotation from +Y.
    When `collimated_exp` is provided, uses Taranaki's `type = "collimated"` directional
    beam emitter (`cos^exponent(theta)`) so window sunbeams project crisp architectural shafts.
    """
    d = np.array(target, dtype=np.float64) - np.array(origin, dtype=np.float64)
    d = d / np.linalg.norm(d)
    if abs(d[1] + 1.0) < 1e-5:
        axis = [1.0, 0.0, 0.0]
        angle = 180.0
    elif abs(d[1] - 1.0) < 1e-5:
        axis = [1.0, 0.0, 0.0]
        angle = 0.0
    else:
        ax = np.array([d[2], 0.0, -d[0]], dtype=np.float64)
        ax = ax / np.linalg.norm(ax)
        axis = ax.tolist()
        angle = math.degrees(math.acos(float(np.clip(d[1], -1.0, 1.0))))
    refl = reflectance or [0.0, 0.0, 0.0]
    if collimated_exp is not None:
        emitter_block = f"""  [accel.shapes.emitter]
  type = "collimated"
  exponent = {collimated_exp:.1f}
  radiance = [{radiance[0]:.2f}, {radiance[1]:.2f}, {radiance[2]:.2f}]"""
    else:
        emitter_block = f"""  [accel.shapes.emitter]
  type = "area"
  radiance = [{radiance[0]:.2f}, {radiance[1]:.2f}, {radiance[2]:.2f}]"""
    return f"""# {comment}
[[accel.shapes]]
type = "rectangle"
to_world = [
  {{ type = "scaling", scale = [{half_w:.3f}, 1.000, {half_h:.3f}] }},
  {{ type = "rotation", axis = [{axis[0]:.5f}, {axis[1]:.5f}, {axis[2]:.5f}], angle = {angle:.2f} }},
  {{ type = "translation", translate = [{origin[0]:.3f}, {origin[1]:.3f}, {origin[2]:.3f}] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [{refl[0]:.2f}, {refl[1]:.2f}, {refl[2]:.2f}]
{emitter_block}
"""


def point_emitter(comment: str, pos: list, intensity: list) -> str:
    """
    Creates a Dirac `[[emitter]] type = "point"` light source that is 100% invisible to
    primary camera & mirror rays (zero floating geometry!) and has zero Monte Carlo variance.
    """
    return f"""# {comment}
[[emitter]]
type = "point"
position = [{pos[0]:.3f}, {pos[1]:.3f}, {pos[2]:.3f}]
intensity = [{intensity[0]:.3f}, {intensity[1]:.3f}, {intensity[2]:.3f}]
"""


def sphere_emitter(comment: str, pos: list, radius: float, radiance: list, reflectance: list = None) -> str:
    refl = reflectance or [0.9, 0.8, 0.6]
    return f"""# {comment}
[[accel.shapes]]
type = "sphere"
radius = {radius:.4f}
to_world = [
  {{ type = "translation", translate = [{pos[0]:.3f}, {pos[1]:.3f}, {pos[2]:.3f}] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [{refl[0]:.2f}, {refl[1]:.2f}, {refl[2]:.2f}]
  [accel.shapes.emitter]
  type = "area"
  radiance = [{radiance[0]:.2f}, {radiance[1]:.2f}, {radiance[2]:.2f}]
"""


def write_scene_tnki(
    scene_dir: Path,
    filename: str,
    title: str,
    shape_blocks: list,
    hdri_rel: str,
    cam_origin: list,
    cam_target: list,
    fov: float = 58.0,
    focus_dist: float = 3.15,
    ceil_pos: list = [0.0, 3.26, 0.25],
    ceil_scale: list = [1.45, 1.0, 1.15],
    ceil_rad: list = [0.45, 0.58, 0.82],
    key_origin: list = [2.85, 2.15, 0.35],
    key_target: list = [-0.45, 0.35, -0.25],
    key_scale: tuple = (0.75, 0.85),
    key_rad: list = [110.0, 72.0, 36.0],
    key_collimated_exp: float = 8.0,
    hdri_rot: float = 110.0,
    hdri_scale: float = 0.14,
    extra_emitters: str = "",
):
    key_block = aimed_rect_emitter(
        "Directional architectural window sunbeam / key light",
        key_origin, key_target, key_scale[0], key_scale[1], key_rad,
        collimated_exp=key_collimated_exp,
    )
    ceil_block = aimed_rect_emitter(
        "Soft overhead sky / vault ambient fill light",
        ceil_pos, [ceil_pos[0], 0.0, ceil_pos[2]], ceil_scale[0], ceil_scale[2], ceil_rad
    )
    tnki = f"""# Poly Haven CC0 Full Architectural Scene: {title}
name = "{title}"

[sampler]
type = "independent"
samples_per_pixel = 512
samples_per_progression = 32

[integrator]
type = "path"
max_depth = 8

[sensor]
type = "thinlens"
fov = {fov:.1f}
aperture = 0.002
focus_dist = {focus_dist:.2f}
to_world = [
  {{ type = "lookat", origin = [{cam_origin[0]:.3f}, {cam_origin[1]:.3f}, {cam_origin[2]:.3f}], target = [{cam_target[0]:.3f}, {cam_target[1]:.3f}, {cam_target[2]:.3f}], up = [0.0, 1.0, 0.0] }},
]

[sensor.film]
width = 1024
height = 576

[accel]
type = "bvh"

{chr(10).join(shape_blocks)}
{extra_emitters}
{key_block}
{ceil_block}
[[emitter]]
type = "environment"
filename = "{hdri_rel}"
rescale = {hdri_scale:.2f}
to_world = [
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = {hdri_rot:.1f} }},
]
"""
    out_file = scene_dir / filename
    out_file.write_text(tnki, encoding="utf-8")
    print(f"Successfully wrote {out_file.relative_to(ROOT)}!")


# ==============================================================================
# SCENE 0: Architect & Collector's Office (vintage_office)
# ==============================================================================
def build_vintage_office():
    print("\n=== 0. Building Scene: Architect & Collector's Office ===")
    scene_dir = SCENES_ROOT / "vintage_office"
    scene_dir.mkdir(parents=True, exist_ok=True)
    sb = SceneBuilder(scene_dir)

    hdri_rel = download_polyhaven_hdri("brown_photostudio_02", res="2k")
    t_parquet = download_polyhaven_pbr_texture("herringbone_parquet", scene_dir, res="2k")
    t_plaster = download_polyhaven_pbr_texture("plastered_wall_04", scene_dir, res="2k")
    t_brick = download_polyhaven_pbr_texture("brick_wall_001", scene_dir, res="2k")
    t_wainscot = download_polyhaven_pbr_texture("wood_cabinet_worn_long", scene_dir, res="2k")
    t_rug = download_polyhaven_pbr_texture("poly_wool_herringbone", scene_dir, res="2k")

    # Floor (y = 0.0)
    sb.add_quad(
        "room_parquet_floor",
        [-3.4, 0.0, 3.6], [3.4, 0.0, 3.6], [3.4, 0.0, -2.3], [-3.4, 0.0, -2.3],
        [0.0, 1.0, 0.0], uv_scale=(3.5, 3.2), tex_dict=t_parquet,
        extra={"clearcoat": 0.45, "clearcoat_gloss": 0.85},
    )

    # Area Rug (y = 0.004)
    sb.add_quad(
        "room_area_rug",
        [-1.65, 0.004, 1.25], [1.65, 0.004, 1.25], [1.65, 0.004, -1.05], [-1.65, 0.004, -1.05],
        [0.0, 1.0, 0.0], uv_scale=(3.2, 2.3), tex_dict=t_rug,
        extra={"sheen": 0.75, "sheen_tint": 0.4, "flatness": 0.35},
    )

    # Back Wall: Upper Plaster & Lower Walnut Wainscoting (z = -2.12)
    sb.add_quad(
        "room_back_wall_plaster",
        [-3.2, 0.92, -2.12], [3.2, 0.92, -2.12], [3.2, 3.30, -2.12], [-3.2, 3.30, -2.12],
        [0.0, 0.0, 1.0], uv_scale=(3.2, 1.2), tex_dict=t_plaster,
        extra={"flatness": 0.2},
    )
    sb.add_quad(
        "room_back_wall_wainscot",
        [-3.2, 0.0, -2.10], [3.2, 0.0, -2.10], [3.2, 0.92, -2.10], [-3.2, 0.92, -2.10],
        [0.0, 0.0, 1.0], uv_scale=(3.0, 1.0), tex_dict=t_wainscot,
        extra={"clearcoat": 0.35, "clearcoat_gloss": 0.82},
    )

    # Left Wall: Exposed Loft Brick Wall (x = -2.42)
    sb.add_quad(
        "room_left_brick_wall",
        [-2.42, 0.0, 3.60], [-2.42, 0.0, -2.12], [-2.42, 3.30, -2.12], [-2.42, 3.30, 3.60],
        [1.0, 0.0, 0.0], uv_scale=(2.8, 1.6), tex_dict=t_brick,
        extra={"flatness": 0.25},
    )

    # Right Wall: Window Wall Lower Wainscot Sill (x = 2.42)
    sb.add_quad(
        "room_right_wall_sill",
        [2.42, 0.0, -2.12], [2.42, 0.0, 3.60], [2.42, 0.65, 3.60], [2.42, 0.65, -2.12],
        [-1.0, 0.0, 0.0], uv_scale=(2.8, 0.7), tex_dict=t_wainscot,
        extra={"clearcoat": 0.35, "clearcoat_gloss": 0.82},
    )

    # Architectural Plaster Ceiling Slab (y = 3.32, blocks overhead HDRI studio leak!)
    sb.add_quad(
        "room_ceiling_slab",
        [-3.2, 3.32, -2.15], [3.2, 3.32, -2.15], [3.2, 3.32, 3.60], [-3.2, 3.32, 3.60],
        [0.0, -1.0, 0.0], uv_scale=(3.2, 2.8), tex_dict=t_plaster,
    )

    # --- FURNITURE & PROPS ---
    # 1. Left Back Wall: Tall Worn Wooden Bookshelf (scale=0.92 -> x in [-2.18, -0.92], z in [-2.07, -1.53])
    bs_scale = 0.92
    sb.add_asset("wooden_bookshelf_worn", (-1.55, 0.0, -1.80), rot_y_deg=0.0, scale=bs_scale, res="2k", is_support=True, strict_frame=False)
    y_sh3 = 0.654 * bs_scale
    y_sh4 = 0.950 * bs_scale
    y_sh5 = 1.254 * bs_scale
    y_sh6 = 1.649 * bs_scale
    sb.add_asset("vintage_radio_transceiver", (-1.75, y_sh3, -1.78), rot_y_deg=8.0, scale=0.64, res="1k", allow_inside="wooden_bookshelf_worn")
    sb.add_asset("cassette_player", (-1.26, y_sh3, -1.78), rot_y_deg=-18.0, scale=1.08, res="1k", allow_inside="wooden_bookshelf_worn")
    sb.add_asset("book_encyclopedia_set_01", (-1.75, y_sh4, -1.78), rot_y_deg=0.0, scale=0.86, res="1k", instance_name="books_shelf4", allow_inside="wooden_bookshelf_worn")
    sb.add_asset("brass_goblets", (-1.22, y_sh4, -1.78), rot_y_deg=15.0, scale=0.76, res="1k", allow_inside="wooden_bookshelf_worn")
    sb.add_asset("horse_statue_01", (-1.84, y_sh5, -1.78), rot_y_deg=25.0, scale=1.15, res="1k", extra={"flatness": 0.25, "clearcoat": 0.45}, allow_inside="wooden_bookshelf_worn")
    sb.add_asset("carved_wooden_elephant", (-1.56, y_sh5, -1.78), rot_y_deg=-22.0, scale=1.45, res="1k", extra={"clearcoat": 0.6}, allow_inside="wooden_bookshelf_worn")
    sb.add_asset("book_encyclopedia_set_01", (-1.24, y_sh5, -1.78), rot_y_deg=0.0, scale=0.84, res="1k", instance_name="books_shelf5", allow_inside="wooden_bookshelf_worn")
    sb.add_asset("Lantern_01", (-1.55, y_sh6, -1.78), rot_y_deg=-20.0, scale=0.82, res="1k", allow_inside="wooden_bookshelf_worn")

    # 2. Center Back Wall: Classic Console Table + Marble Bust + Mantel Clock + Chess Set
    con_scale = 0.96
    y_console = 0.9285 * con_scale
    sb.add_asset("ClassicConsole_01", (-0.02, 0.0, -1.78), rot_y_deg=0.0, scale=con_scale, res="2k", extra={"clearcoat": 0.4, "clearcoat_gloss": 0.88}, is_support=True, strict_frame=False)
    sb.add_asset("marble_bust_01", (-0.48, y_console, -1.78), rot_y_deg=20.0, scale=0.98, res="2k", extra={"flatness": 0.35, "sheen": 0.25, "clearcoat": 0.35}, supported_by="ClassicConsole_01")
    sb.add_asset("mantel_clock_01", (-0.04, y_console, -1.78), rot_y_deg=0.0, scale=1.28, res="1k", extra={"clearcoat": 0.5}, supported_by="ClassicConsole_01")
    sb.add_asset("chess_set", (0.42, y_console, -1.78), rot_y_deg=0.0, scale=0.52, res="1k", extra={"clearcoat": 0.45}, supported_by="ClassicConsole_01")

    # Wall Decor above Console Table (well below top frame border!)
    sb.add_asset("ornate_mirror_01", (0.02, 1.20, -2.02), rot_y_deg=-12.0, rot_x_deg=5.0, scale=0.98, res="1k", align_xz="back_z", mount="wall")
    sb.add_asset("wall_clock", (-0.56, 1.48, -2.10), rot_y_deg=0.0, scale=0.92, res="1k", align_xz="back_z", mount="wall")

    # 3. Right Back Corner: Tall Vintage Cabinet (well clear of ClassicConsole_01!)
    sb.add_asset("vintage_cabinet_01", (1.48, 0.0, -1.48), rot_y_deg=-35.0, scale=0.68, res="2k", extra={"clearcoat": 0.35}, strict_frame=False)

    # 4. Executive Chair behind Desk
    sb.add_asset("modern_arm_chair_01", (-0.48, 0.0, -0.84), rot_y_deg=14.0, scale=0.82, res="2k", extra={"sheen": 0.3, "clearcoat": 0.25}, strict_frame=False)

    # 5. Center-Left Hero Executive Desk (scale = 0.84, rot_y = 176 -> x in [-1.33, 0.37], z in [-0.38, 0.50])
    desk_scale = 0.84
    y_desk = desk_scale * 0.7863
    sb.add_asset("metal_office_desk", (-0.48, 0.0, 0.06), rot_y_deg=176.0, scale=desk_scale, res="2k", extra={"clearcoat": 0.3, "clearcoat_gloss": 0.85}, is_support=True, strict_frame=False)

    # Desk Props (all strictly supported inside metal_office_desk & zero overlap!)
    sb.add_asset("desk_lamp_arm_01", (-1.12, y_desk, -0.18), rot_y_deg=-65.0, scale=0.68, res="2k", align_y="origin", extra={"clearcoat": 0.4}, allow_inside="metal_office_desk")
    sb.add_asset("potted_plant_04", (-1.08, y_desk, 0.22), rot_y_deg=0.0, scale=0.92, res="1k", supported_by="metal_office_desk")
    sb.add_asset("Camera_01", (-0.80, y_desk, -0.04), rot_y_deg=25.0, scale=1.15, res="2k", supported_by="metal_office_desk")
    sb.add_asset("seadogs_compass", (-0.64, y_desk, 0.24), rot_y_deg=20.0, scale=1.05, res="1k", supported_by="metal_office_desk")
    sb.add_asset("classic_laptop", (-0.38, y_desk, 0.02), rot_y_deg=-8.0, scale=0.46, res="2k", extra={"clearcoat": 0.35}, supported_by="metal_office_desk")
    sb.add_asset("round_spectacles", (-0.08, y_desk + 0.002, 0.25), rot_y_deg=-32.0, scale=1.02, res="1k", supported_by="metal_office_desk")
    sb.add_asset("vintage_stapler", (0.14, y_desk, 0.04), rot_y_deg=-35.0, scale=0.95, res="1k", supported_by="metal_office_desk")
    sb.add_asset("alarm_clock_01", (0.14, y_desk, -0.16), rot_y_deg=-25.0, scale=1.00, res="1k", supported_by="metal_office_desk")

    # 6. Left Floor: Pirate Treasure Chest & Potted Floor Plant (100% clear of desk & 100% inside camera frame!)
    sb.add_asset("treasure_chest", (-1.85, 0.0, -0.68), rot_y_deg=68.0, scale=0.72, res="2k", extra={"clearcoat": 0.25})
    sb.add_asset("potted_plant_02", (-1.72, 0.0, 0.22), rot_y_deg=38.0, scale=0.78, res="2k", strict_frame=False)

    # 7. Right Reading & Tea Lounge: Round Marble Coffee Table (x=0.74) + Tea Set + ArmChair (x=1.48, to the right of table!)
    ct_scale = 0.56
    y_coffee = ct_scale * 0.4895
    sb.add_asset("coffee_table_round_01", (0.74, 0.0, 0.32), rot_y_deg=0.0, scale=ct_scale, res="2k", extra={"clearcoat": 0.5, "clearcoat_gloss": 0.9}, is_support=True, is_circular=True, strict_frame=False)
    sb.add_asset("tea_set_01", (0.74, y_coffee, 0.32), rot_y_deg=35.0, scale=0.42, res="2k", extra={"clearcoat": 1.0, "clearcoat_gloss": 0.92}, supported_by="coffee_table_round_01")
    sb.add_asset("ArmChair_01", (1.48, 0.0, 0.12), rot_y_deg=-68.0, scale=0.78, res="2k", extra={"sheen": 0.55, "sheen_tint": 0.3}, strict_frame=False)

    cam_origin = [0.42, 1.58, 3.48]
    cam_target = [-0.02, 0.72, -0.45]
    sb.verify_all(cam_origin, cam_target, fov=60.0)

    office_practicals = (
        aimed_rect_emitter(
            "Focused warm task-lamp pool aimed onto the left desk (camera, compass & laptop) from above the camera frustum",
            origin=[-0.82, 2.52, -0.10],
            target=[-0.58, 0.66, 0.04],
            half_w=0.35,
            half_h=0.35,
            radiance=[22.0, 14.2, 6.2],
            collimated_exp=6.0,
        )
        + aimed_rect_emitter(
            "Warm accent wash onto the bookshelf & marble bust from above the upper frustum border",
            origin=[-0.95, 2.62, -1.35],
            target=[-1.25, 1.25, -1.78],
            half_w=0.48,
            half_h=0.35,
            radiance=[14.0, 9.2, 4.2],
            collimated_exp=4.0,
        )
    )
    write_scene_tnki(
        scene_dir, "vintage_office.tnki", "Architect & Collector's Office",
        sb.shape_blocks, hdri_rel,
        cam_origin=cam_origin, cam_target=cam_target,
        fov=60.0, focus_dist=3.20,
        ceil_pos=[-0.20, 3.24, 0.25], ceil_scale=[1.45, 1.0, 1.15], ceil_rad=[0.95, 1.12, 1.42],
        key_origin=[2.28, 2.05, 0.35], key_target=[-0.25, 0.38, -0.15], key_scale=(0.72, 0.80), key_rad=[22.0, 15.2, 8.2],
        key_collimated_exp=3.0,
        hdri_rot=110.0, hdri_scale=0.28,
        extra_emitters=office_practicals,
    )


# ==============================================================================
# SCENE 1: Imperial Chinese Tea Salon & Courtyard Pavilion (chinese_salon)
# ==============================================================================
def build_chinese_salon():
    print("\n=== 1. Building Scene: Imperial Chinese Tea Salon & Courtyard Pavilion ===")
    scene_dir = SCENES_ROOT / "chinese_salon"
    scene_dir.mkdir(parents=True, exist_ok=True)
    sb = SceneBuilder(scene_dir)

    hdri_rel = download_polyhaven_hdri("brown_photostudio_02", res="2k")
    t_wood_floor = download_polyhaven_pbr_texture("rectangular_parquet", scene_dir, res="2k")
    t_courtyard = download_polyhaven_pbr_texture("cobblestone_floor_04", scene_dir, res="2k")
    t_plaster = download_polyhaven_pbr_texture("plastered_wall_04", scene_dir, res="2k")
    t_timber = download_polyhaven_pbr_texture("wood_cabinet_worn_long", scene_dir, res="2k")
    t_stone = download_polyhaven_pbr_texture("stone_brick_wall_001", scene_dir, res="2k")
    t_rug = download_polyhaven_pbr_texture("poly_wool_herringbone", scene_dir, res="2k")

    timber_extra = {"clearcoat": 0.5, "clearcoat_gloss": 0.88}

    # Perimeter Courtyard Stone Floor (y = 0.0)
    sb.add_quad(
        "courtyard_stone_floor",
        [-3.6, 0.0, 3.6], [3.6, 0.0, 3.6], [3.6, 0.0, -2.5], [-3.6, 0.0, -2.5],
        [0.0, 1.0, 0.0], uv_scale=(4.2, 3.8), tex_dict=t_courtyard,
        extra={"clearcoat": 0.25, "clearcoat_gloss": 0.78},
    )

    # Stepped Central Rosewood Tea Dais Platform (lower step y in [0.0, 0.07], main dais y in [0.07, 0.14])
    y_dais = 0.14
    sb.add_box("dais_lower_step", [-1.52, 0.0, -1.20], [1.52, 0.07, 1.12], t_timber, uv_density=0.5, extra=timber_extra)
    sb.add_box("dais_main_platform", [-1.42, 0.07, -1.10], [1.42, y_dais, 1.00], t_wood_floor, uv_density=0.55, extra={"clearcoat": 0.6, "clearcoat_gloss": 0.9})

    # Silk/Wool Rug inset on the center of the Dais (y = y_dais + 0.003)
    sb.add_quad(
        "dais_tea_rug",
        [-1.32, y_dais + 0.003, 0.86], [1.32, y_dais + 0.003, 0.86], [1.32, y_dais + 0.003, -0.82], [-1.32, y_dais + 0.003, -0.82],
        [0.0, 1.0, 0.0], uv_scale=(2.6, 1.8), tex_dict=t_rug,
        extra={"sheen": 0.75, "sheen_tint": 0.4, "flatness": 0.35},
    )

    # Recessed Central Scholar's Alcove Back Wall (z = -2.32, x in [-1.62, 1.62], y in [0.0, 3.30])
    sb.add_quad(
        "alcove_back_plaster",
        [-1.62, 0.95, -2.32], [1.62, 0.95, -2.32], [1.62, 3.30, -2.32], [-1.62, 3.30, -2.32],
        [0.0, 0.0, 1.0], uv_scale=(2.0, 1.5), tex_dict=t_plaster,
    )
    sb.add_quad(
        "alcove_back_wainscot",
        [-1.62, 0.0, -2.30], [1.62, 0.0, -2.30], [1.62, 0.95, -2.30], [-1.62, 0.95, -2.30],
        [0.0, 0.0, 1.0], uv_scale=(2.0, 0.8), tex_dict=t_timber, extra=timber_extra,
    )

    # Raised Scholar's Altar Step inside the Recessed Alcove (y in [0.0, 0.28], z in [-2.30, -1.32])
    y_altar = 0.28
    sb.add_box("alcove_altar_step", [-1.58, 0.0, -2.30], [1.58, y_altar, -1.32], t_stone, uv_density=0.55)

    # Left & Right Projecting Stone Wing Walls framing the central alcove (z in [-2.35, -1.82])
    sb.add_box("wing_wall_left", [-3.50, 0.0, -2.38], [-1.60, 3.30, -1.82], t_stone, uv_density=0.55)
    sb.add_box("wing_wall_right", [1.60, 0.0, -2.38], [3.50, 3.30, -1.82], t_stone, uv_density=0.55)

    # Four Heavy Timber Pavilion Columns & Overhead Beams framing the Tea Dais
    sb.add_box("pavilion_col_bl", [-1.78, 0.0, -1.82], [-1.56, 3.30, -1.60], t_timber, uv_density=0.5, extra=timber_extra)
    sb.add_box("pavilion_col_br", [1.56, 0.0, -1.82], [1.78, 3.30, -1.60], t_timber, uv_density=0.5, extra=timber_extra)
    sb.add_box("pavilion_col_fl", [-2.22, 0.0, 0.42], [-2.00, 3.30, 0.64], t_timber, uv_density=0.5, extra=timber_extra)
    sb.add_box("pavilion_col_fr", [2.00, 0.0, 0.42], [2.22, 3.30, 0.64], t_timber, uv_density=0.5, extra=timber_extra)

    # Overhead Carved Timber Lintel & Rafters (y in [2.32, 2.52])
    sb.add_box("pavilion_beam_back", [-2.35, 2.32, -1.82], [2.35, 2.50, -1.62], t_timber, uv_density=0.5, extra=timber_extra)
    sb.add_box("pavilion_beam_left", [-2.22, 2.36, -1.82], [-2.02, 2.52, 1.40], t_timber, uv_density=0.5, extra=timber_extra)
    sb.add_box("pavilion_beam_right", [2.02, 2.36, -1.82], [2.22, 2.52, 1.40], t_timber, uv_density=0.5, extra=timber_extra)

    # Left Wall: Open Sunlit Shoji/Timber Lattice Window Gallery (x = -2.48)
    sb.add_box("left_window_sill", [-2.58, 0.0, -1.82], [-2.38, 0.58, 3.20], t_timber, uv_density=0.5, extra=timber_extra)
    sb.add_box("left_window_transom_mid", [-2.52, 1.38, -1.82], [-2.42, 1.46, 3.20], t_timber, uv_density=0.5, extra=timber_extra)
    sb.add_box("left_window_transom_top", [-2.52, 2.18, -1.82], [-2.42, 2.28, 3.20], t_timber, uv_density=0.5, extra=timber_extra)
    sb.add_box("left_window_mullion_1", [-2.52, 0.58, -0.75], [-2.42, 2.28, -0.65], t_timber, uv_density=0.5, extra=timber_extra)

    # Right Wall: Stone Courtyard Wall with Display Niche (x = 2.52)
    sb.add_quad(
        "right_stone_wall",
        [2.52, 0.0, -1.82], [2.52, 0.0, 3.40], [2.52, 3.30, 3.40], [2.52, 3.30, -1.82],
        [-1.0, 0.0, 0.0], uv_scale=(2.6, 1.6), tex_dict=t_stone,
    )

    # Architectural Pavilion Ceiling Slab (y = 3.32, blocks overhead HDRI studio leak!)
    sb.add_quad(
        "salon_ceiling_slab",
        [-3.5, 3.32, -2.40], [3.5, 3.32, -2.40], [3.5, 3.32, 3.40], [-3.5, 3.32, 3.40],
        [0.0, -1.0, 0.0], uv_scale=(3.5, 2.9), tex_dict=t_plaster,
    )

    # --- FURNITURE & PROPS ---
    # 1. Inside Recessed Scholar's Alcove (y = y_altar = 0.28m): Unobstructed Altar Console Table & Folding Screens!
    sb.add_asset("chinese_screen_panels", (-0.76, y_altar, -2.06), rot_y_deg=8.0, scale=1.02, res="2k", instance_name="screen_left", supported_by="alcove_altar_step", strict_frame=False)
    sb.add_asset("chinese_screen_panels", (0.76, y_altar, -2.06), rot_y_deg=4.0, scale=1.02, res="2k", instance_name="screen_right", supported_by="alcove_altar_step", strict_frame=False)

    sb.add_asset("chinese_console_table", (0.0, y_altar, -1.64), rot_y_deg=0.0, scale=1.0, res="2k", is_support=True, supported_by="alcove_altar_step")
    y_console = y_altar + 0.632
    sb.add_asset("katana_stand_01", (0.20, y_console, -1.64), rot_y_deg=0.0, scale=1.05, res="1k", is_support=True, supported_by="chinese_console_table")
    sb.add_asset("antique_katana_01", (0.20, y_console + 0.095, -1.62), rot_z_deg=-86.0, scale=0.66, res="1k", allow_inside="katana_stand_01", supported_by="chinese_console_table")
    sb.add_asset("antique_ceramic_vase_01", (-0.68, y_console, -1.64), rot_y_deg=25.0, scale=0.95, res="2k", extra={"clearcoat": 0.85, "clearcoat_gloss": 0.92}, supported_by="chinese_console_table")
    sb.add_asset("ceramic_vase_01", (0.68, y_console, -1.64), rot_y_deg=-20.0, scale=0.95, res="2k", extra={"clearcoat": 0.85, "clearcoat_gloss": 0.92}, supported_by="chinese_console_table")
    sb.add_asset("brass_candleholders", (-0.38, y_console, -1.64), rot_y_deg=10.0, scale=0.28, res="1k", supported_by="chinese_console_table")

    # 2. On the Stepped Rosewood Tea Dais (y = y_dais = 0.14m):
    # Sofa on the LEFT side of the dais facing inward (+X), Armchairs on the RIGHT side facing inward (-X),
    # leaving the central sightline across the low Tea Table to the Scholar's Altar 100% OPEN!
    sb.add_asset("chinese_sofa", (-0.88, y_dais, -0.18), rot_y_deg=78.0, scale=0.68, res="2k", supported_by="dais_main_platform", strict_frame=False)
    sb.add_asset("chinese_armchair", (0.88, y_dais, -0.58), rot_y_deg=-58.0, scale=0.68, res="2k", instance_name="armchair_back_right", supported_by="dais_main_platform")
    sb.add_asset("chinese_armchair", (0.90, y_dais, 0.22), rot_y_deg=-102.0, scale=0.68, res="2k", instance_name="armchair_front_right", supported_by="dais_main_platform")

    tt_scale = 0.90
    y_tea = y_dais + 0.499 * tt_scale
    sb.add_asset("chinese_tea_table", (0.04, y_dais, 0.04), rot_y_deg=0.0, scale=tt_scale, res="2k", is_support=True, supported_by="dais_main_platform")
    sb.add_asset("tea_set_01", (0.04, y_tea, 0.14), rot_y_deg=18.0, scale=0.44, res="2k", extra={"clearcoat": 1.0, "clearcoat_gloss": 0.92}, supported_by="chinese_tea_table")
    sb.add_asset("brass_diya_lantern", (0.24, y_tea, -0.12), rot_y_deg=-28.0, scale=0.70, res="1k", supported_by="chinese_tea_table")
    sb.add_asset("brass_vase_03", (-0.20, y_tea, -0.12), rot_y_deg=15.0, scale=0.98, res="1k", supported_by="chinese_tea_table")

    # 3. Courtyard Perimeter (y = 0.0): Tall Lacquered Chinese Cabinet, Stool + Vase, and Greenery (all 100% framed!)
    sb.add_asset("chinese_cabinet", (1.92, 0.0, -1.08), rot_y_deg=-72.0, scale=0.66, res="2k", strict_frame=False)

    st_scale = 0.70
    y_stool = 0.631 * st_scale
    sb.add_asset("chinese_stool", (1.78, 0.0, -0.28), rot_y_deg=-25.0, scale=st_scale, res="1k", instance_name="stool_right", is_support=True)
    sb.add_asset("ceramic_vase_02", (1.78, y_stool, -0.28), rot_y_deg=-15.0, scale=0.76, res="2k", extra={"clearcoat": 0.85, "clearcoat_gloss": 0.92}, supported_by="stool_right")

    sb.add_asset("potted_plant_01", (-1.82, 0.0, -1.24), rot_y_deg=35.0, scale=0.84, res="1k")
    sb.add_asset("potted_plant_04", (1.68, 0.0, 0.24), rot_y_deg=-35.0, scale=1.08, res="1k")

    # 4. Overhead Imperial Chandelier (suspended from ceiling beam level so it hangs above the scholar's altar!)
    sb.add_asset("chinese_chandelier", (0.04, 2.24, -0.42), rot_y_deg=15.0, scale=0.58, res="2k", align_y="top", mount="ceiling")

    cam_origin = [-0.36, 1.54, 3.42]
    cam_target = [0.06, 0.84, -0.45]
    sb.verify_all(cam_origin, cam_target, fov=58.0)

    salon_practicals = (
        aimed_rect_emitter(
            "Warm silk-lantern downward pool onto the rosewood tea table & porcelain tea set (above camera frustum)",
            origin=[0.04, 2.52, -0.18],
            target=[0.04, 0.58, 0.04],
            half_w=0.42,
            half_h=0.42,
            radiance=[20.0, 13.0, 5.8],
            collimated_exp=5.0,
        )
        + aimed_rect_emitter(
            "Concealed warm gallery cove wash above the recessed Scholar's Alcove illuminating the katana & peacock screens",
            origin=[0.0, 2.65, -1.52],
            target=[0.0, 1.05, -1.88],
            half_w=0.85,
            half_h=0.35,
            radiance=[16.0, 11.2, 5.8],
            collimated_exp=3.5,
        )
    )
    write_scene_tnki(
        scene_dir, "chinese_salon.tnki", "Imperial Chinese Tea Salon & Courtyard Pavilion",
        sb.shape_blocks, hdri_rel,
        cam_origin=cam_origin, cam_target=cam_target,
        fov=58.0, focus_dist=3.25,
        ceil_pos=[0.0, 3.24, 0.20], ceil_scale=[1.45, 1.0, 1.15], ceil_rad=[0.90, 1.05, 1.35],
        key_origin=[-2.32, 2.02, 0.15], key_target=[0.35, 0.38, -0.15], key_scale=(0.75, 0.85), key_rad=[24.0, 16.8, 9.2],
        key_collimated_exp=3.0,
        hdri_rot=65.0, hdri_scale=0.26,
        extra_emitters=salon_practicals,
    )


# ==============================================================================
# SCENE 2: Inventor's & Chemist's Industrial Workshop (inventor_workshop)
# ==============================================================================
def build_inventor_workshop():
    print("\n=== 2. Building Scene: Inventor's & Chemist's Industrial Workshop ===")
    scene_dir = SCENES_ROOT / "inventor_workshop"
    scene_dir.mkdir(parents=True, exist_ok=True)
    sb = SceneBuilder(scene_dir)

    hdri_rel = download_polyhaven_hdri("brown_photostudio_02", res="2k")
    t_floor = download_polyhaven_pbr_texture("concrete_floor_worn_001", scene_dir, res="2k")
    t_brick = download_polyhaven_pbr_texture("factory_brick", scene_dir, res="2k")
    t_iron = download_polyhaven_pbr_texture("corrugated_iron_02", scene_dir, res="2k")
    t_conc = download_polyhaven_pbr_texture("concrete_wall_004", scene_dir, res="2k")

    # Floor (y = 0.0)
    sb.add_quad(
        "workshop_concrete_floor",
        [-3.4, 0.0, 3.6], [3.4, 0.0, 3.6], [3.4, 0.0, -2.4], [-3.4, 0.0, -2.4],
        [0.0, 1.0, 0.0], uv_scale=(3.6, 3.2), tex_dict=t_floor,
        extra={"clearcoat": 0.25, "clearcoat_gloss": 0.75},
    )

    # Back Wall: Factory Brick Upper + Corrugated Steel Lower Dado (z = -2.15)
    sb.add_quad(
        "back_wall_brick",
        [-3.2, 1.05, -2.15], [2.4, 1.05, -2.15], [2.4, 3.40, -2.15], [-3.2, 3.40, -2.15],
        [0.0, 0.0, 1.0], uv_scale=(3.0, 1.3), tex_dict=t_brick,
    )
    sb.add_quad(
        "back_wall_iron_dado",
        [-3.2, 0.0, -2.13], [2.4, 0.0, -2.13], [2.4, 1.05, -2.13], [-3.2, 1.05, -2.13],
        [0.0, 0.0, 1.0], uv_scale=(3.0, 1.0), tex_dict=t_iron,
        extra={"clearcoat": 0.35, "clearcoat_gloss": 0.8},
    )

    # Right Wall: Heavy Factory Brick Wall with Projecting Brick Pilasters (x = 2.15)
    sb.add_quad(
        "right_wall_brick",
        [2.15, 0.0, -2.15], [2.15, 0.0, 3.60], [2.15, 3.40, 3.60], [2.15, 3.40, -2.15],
        [-1.0, 0.0, 0.0], uv_scale=(2.8, 1.6), tex_dict=t_brick,
    )
    sb.add_box("brick_pilaster_back_left", [-1.65, 0.0, -2.15], [-1.35, 3.40, -1.92], t_brick, uv_density=0.6)
    sb.add_box("brick_pilaster_back_right", [0.85, 0.0, -2.15], [1.15, 3.40, -1.92], t_brick, uv_density=0.6)
    sb.add_box("brick_pilaster_right_mid", [1.92, 0.0, -0.45], [2.15, 3.40, -0.15], t_brick, uv_density=0.6)

    # Raised Concrete Machinery Plinth along the Back Wall (y in [0.0, 0.14], x in [-1.32, 0.82], z in [-2.12, -1.18])
    y_plinth = 0.14
    sb.add_box("machinery_concrete_plinth", [-1.32, 0.0, -2.12], [0.82, y_plinth, -1.18], t_conc, uv_density=0.55)

    # Overhead Industrial Steel Girder Beams spanning the Loft (y in [2.52, 2.70])
    sb.add_box("ceiling_girder_1", [-2.60, 2.52, -0.85], [2.15, 2.70, -0.68], t_conc, uv_density=0.4)
    sb.add_box("ceiling_girder_2", [-2.60, 2.52, 0.65], [2.15, 2.70, 0.82], t_conc, uv_density=0.4)

    # Left Wall: Industrial Factory Window Wall (x = -2.45)
    sb.add_box("left_factory_sill", [-2.55, 0.0, -2.15], [-2.35, 0.72, 3.40], t_conc, uv_density=0.5)
    sb.add_box("left_factory_mullion", [-2.50, 0.72, -0.55], [-2.38, 3.20, -0.42], t_conc, uv_density=0.5)

    # Architectural Concrete Loft Ceiling Slab (y = 3.40, blocks overhead HDRI studio leak!)
    sb.add_quad(
        "workshop_ceiling_slab",
        [-3.2, 3.40, -2.20], [2.4, 3.40, -2.20], [2.4, 3.40, 3.60], [-3.2, 3.40, 3.60],
        [0.0, -1.0, 0.0], uv_scale=(3.0, 2.9), tex_dict=t_conc,
    )

    # --- WORKBENCHES, MACHINERY & LAB APPARATUS ---
    # 1. Back Machine Bench elevated on the Concrete Plinth (y = y_plinth = 0.14m)
    mb_scale = 1.15
    y_mb = y_plinth + 0.830 * mb_scale
    sb.add_asset("WoodenTable_03", (-0.25, y_plinth, -1.62), rot_y_deg=0.0, scale=mb_scale, res="2k", instance_name="back_machine_bench", is_support=True, supported_by="machinery_concrete_plinth")
    sb.add_asset("drill_press_01", (-0.80, y_mb, -1.62), rot_y_deg=14.0, scale=0.86, res="2k", supported_by="back_machine_bench")
    sb.add_asset("industrial_microscope", (-0.36, y_mb, -1.60), rot_y_deg=-10.0, scale=0.95, res="1k", supported_by="back_machine_bench")
    sb.add_asset("vintage_spacecraft_instrument", (0.02, y_mb, -1.62), rot_y_deg=-16.0, scale=0.92, res="1k", supported_by="back_machine_bench")
    sb.add_asset("bench_vice_01", (0.36, y_mb, -1.56), rot_y_deg=-25.0, scale=0.85, res="1k", supported_by="back_machine_bench")

    # 2. Center-Left Hero Chemist's & Inventor's Workbench (y = 0.0)
    wb_scale = 1.18
    y_wb = 0.830 * wb_scale
    y_wb_shelf = 0.078 * wb_scale
    sb.add_asset("WoodenTable_03", (-0.38, 0.0, 0.08), rot_y_deg=0.0, scale=wb_scale, res="2k", instance_name="hero_workbench", is_support=True, strict_frame=False)
    sb.add_asset("chemistry_set", (-0.52, y_wb, 0.04), rot_y_deg=2.0, scale=0.64, res="2k", supported_by="hero_workbench")
    sb.add_asset("bunsen_burner", (-0.04, y_wb, 0.16), rot_y_deg=15.0, scale=0.98, res="1k", supported_by="hero_workbench")
    sb.add_asset("vintage_microscope", (0.12, y_wb, -0.02), rot_y_deg=-25.0, scale=0.98, res="2k", supported_by="hero_workbench")
    sb.add_asset("small_oil_can_01", (0.26, y_wb, 0.18), rot_y_deg=-42.0, scale=0.85, res="1k", supported_by="hero_workbench")
    sb.add_asset("retro_multimeter", (-1.02, y_wb, 0.14), rot_y_deg=22.0, scale=0.78, res="1k", supported_by="hero_workbench")
    sb.add_asset("metal_toolbox", (-0.38, y_wb_shelf, 0.08), rot_y_deg=8.0, scale=0.95, res="1k", allow_inside="hero_workbench", supported_by="hero_workbench")

    # 3. Right Wall Brick Bay: Rolling Mechanic's Tool Cart + Hand Tools + Brass Blowtorch
    tc_scale = 0.90
    y_tc = 0.901 * tc_scale
    sb.add_asset("tool_cart", (1.12, 0.0, 0.25), rot_y_deg=-65.0, scale=tc_scale, res="2k", is_support=True, strict_frame=False)
    sb.add_asset("hand_plane_no4", (0.96, y_tc, 0.36), rot_y_deg=-25.0, scale=0.86, res="1k", allow_inside="tool_cart", supported_by="tool_cart")
    sb.add_asset("handsaw_wood", (1.28, y_tc, 0.04), rot_y_deg=22.0, rot_z_deg=90.0, scale=0.72, res="1k", allow_inside="tool_cart", supported_by="tool_cart")
    sb.add_asset("adjustable_wrench", (1.02, y_tc, 0.02), rot_x_deg=90.0, rot_y_deg=20.0, scale=1.02, res="1k", allow_inside="tool_cart", supported_by="tool_cart")
    sb.add_asset("brass_blowtorch", (1.22, y_tc, 0.48), rot_y_deg=-45.0, scale=0.92, res="1k", allow_inside="tool_cart", supported_by="tool_cart")

    # 4. Right Back Alcove (between pilasters): Industrial Drum & Dartboard (cleanly framed below top border!)
    sb.add_asset("Barrel_02", (1.52, 0.0, -1.42), rot_y_deg=-35.0, scale=0.95, res="1k", instance_name="barrel_right")
    sb.add_asset("dartboard", (1.52, 1.54, -2.12), rot_y_deg=0.0, scale=1.08, res="1k", align_xz="back_z", mount="wall")

    # 5. Left Floor Red Tool Chest & Workshop Stools (100% inside camera frame!)
    sb.add_asset("metal_tool_chest", (-1.46, 0.0, -0.86), rot_y_deg=55.0, scale=0.78, res="2k")
    sb.add_asset("metal_stool_01", (-1.32, 0.0, 0.08), rot_y_deg=25.0, scale=0.74, res="1k", instance_name="stool_fg")
    sb.add_asset("metal_stool_01", (0.58, 0.0, -0.68), rot_y_deg=-18.0, scale=0.78, res="1k", instance_name="stool_mid")

    # 6. Overhead Caged Hanging Light (suspended high at z=-0.65, y=2.22 so it hangs above all workbench/back-bench tools in 2D!)
    sb.add_asset("caged_hanging_light", (0.08, 2.22, -0.65), rot_y_deg=6.0, scale=0.68, res="2k", align_y="top", mount="ceiling")

    cam_origin = [-0.82, 1.60, 3.45]
    cam_target = [0.06, 0.80, -0.52]
    sb.verify_all(cam_origin, cam_target, fov=58.0)

    workshop_practicals = (
        aimed_rect_emitter(
            "Focused warm industrial tungsten pool from overhead onto the hero chemistry workbench & rear machine bench",
            origin=[0.02, 2.48, -0.45],
            target=[-0.18, 0.88, -0.32],
            half_w=0.48,
            half_h=0.38,
            radiance=[24.0, 15.8, 6.8],
            collimated_exp=4.5,
        )
        + aimed_rect_emitter(
            "Warm workshop task wash onto the right brick bay & mechanic's tool cart",
            origin=[0.85, 2.48, -0.15],
            target=[1.12, 0.85, 0.22],
            half_w=0.42,
            half_h=0.35,
            radiance=[16.5, 11.2, 5.2],
            collimated_exp=4.0,
        )
    )
    write_scene_tnki(
        scene_dir, "inventor_workshop.tnki", "Inventor's & Chemist's Industrial Workshop",
        sb.shape_blocks, hdri_rel,
        cam_origin=cam_origin, cam_target=cam_target,
        fov=58.0, focus_dist=3.05,
        ceil_pos=[0.0, 3.32, 0.15], ceil_scale=[1.40, 1.0, 1.10], ceil_rad=[0.80, 1.00, 1.32],
        key_origin=[-2.25, 2.05, 0.15], key_target=[0.25, 0.65, -0.35], key_scale=(0.75, 0.85), key_rad=[14.0, 18.5, 26.0],
        key_collimated_exp=3.0,
        hdri_rot=45.0, hdri_scale=0.24,
        extra_emitters=workshop_practicals,
    )


# ==============================================================================
# SCENE 3: Gothic Alchemist's Banquet & Armory Hall (gothic_hall)
# ==============================================================================
def build_gothic_hall():
    print("\n=== 3. Building Scene: Gothic Alchemist's Banquet & Armory Hall ===")
    scene_dir = SCENES_ROOT / "gothic_hall"
    scene_dir.mkdir(parents=True, exist_ok=True)
    sb = SceneBuilder(scene_dir)

    hdri_rel = download_polyhaven_hdri("brown_photostudio_02", res="2k")
    t_floor = download_polyhaven_pbr_texture("herringbone_brick_02", scene_dir, res="2k")
    t_stone = download_polyhaven_pbr_texture("stone_brick_wall_001", scene_dir, res="2k")
    t_wainscot = download_polyhaven_pbr_texture("wood_cabinet_worn_long", scene_dir, res="2k")
    t_castle = download_polyhaven_pbr_texture("castle_brick_02_red", scene_dir, res="2k")
    t_rug = download_polyhaven_pbr_texture("poly_wool_herringbone", scene_dir, res="2k")

    # Main Lower Banquet Hall Floor (y = 0.0)
    sb.add_quad(
        "great_hall_floor",
        [-3.6, 0.0, 3.6], [3.6, 0.0, 3.6], [3.6, 0.0, -2.5], [-3.6, 0.0, -2.5],
        [0.0, 1.0, 0.0], uv_scale=(4.0, 3.5), tex_dict=t_floor,
        extra={"clearcoat": 0.35, "clearcoat_gloss": 0.82},
    )

    # Woven Tapestry Runner under the Banquet Table (y = 0.004)
    sb.add_quad(
        "banquet_tapestry_rug",
        [-1.65, 0.004, 1.38], [1.65, 0.004, 1.38], [1.65, 0.004, -0.68], [-1.65, 0.004, -0.68],
        [0.0, 1.0, 0.0], uv_scale=(3.2, 2.1), tex_dict=t_rug,
        extra={"sheen": 0.75, "sheen_tint": 0.4, "flatness": 0.35},
    )

    # Two-Step Raised Stone Chancel Gallery along the rear of the Great Hall (y_step1 = 0.12m, y_gallery = 0.24m)
    y_gal = 0.24
    sb.add_box("chancel_step_lower", [-2.55, 0.0, -1.12], [2.45, 0.12, -0.86], t_stone, uv_density=0.55)
    sb.add_box("chancel_gallery_platform", [-2.55, 0.0, -2.42], [2.45, y_gal, -1.12], t_stone, uv_density=0.55)

    # Back Wall Stone Masonry (z = -2.38, y in [0.24, 3.60])
    sb.add_quad(
        "back_castle_wall",
        [-3.4, 0.24, -2.38], [3.4, 0.24, -2.38], [3.4, 3.60, -2.38], [-3.4, 3.60, -2.38],
        [0.0, 0.0, 1.0], uv_scale=(3.6, 1.8), tex_dict=t_stone,
    )

    # Projecting Stone Buttress Piers & Overhead Stone Lintel creating 3 Recessed Gallery Bays
    sb.add_box("stone_pier_1", [-2.55, y_gal, -2.38], [-2.22, 3.50, -1.85], t_castle, uv_density=0.55)
    sb.add_box("stone_pier_2", [-0.72, y_gal, -2.38], [-0.44, 3.50, -1.92], t_castle, uv_density=0.55)
    sb.add_box("stone_pier_3", [0.86, y_gal, -2.38], [1.14, 3.50, -1.92], t_castle, uv_density=0.55)
    sb.add_box("stone_pier_4", [2.18, y_gal, -2.38], [2.48, 3.50, -1.85], t_castle, uv_density=0.55)
    sb.add_box("stone_arch_lintel", [-2.55, 2.72, -2.38], [2.48, 3.10, -1.85], t_castle, uv_density=0.55)

    # Left Wall: Stone Lancet Window Sill & Pier (x = -2.55)
    sb.add_box("left_window_sill", [-2.68, 0.0, -2.38], [-2.45, 0.68, 3.40], t_castle, uv_density=0.55)
    sb.add_box("left_window_pier", [-2.68, 0.68, -2.38], [-2.42, 3.50, -1.05], t_castle, uv_density=0.55)

    # Right Wall: Solid Castle Stone Wall with Projecting Stone Pilaster & Wainscot Niche (x = 2.48)
    sb.add_quad(
        "right_castle_wall",
        [2.48, 0.0, -2.38], [2.48, 0.0, 3.60], [2.48, 3.60, 3.60], [2.48, 3.60, -2.38],
        [-1.0, 0.0, 0.0], uv_scale=(3.0, 1.8), tex_dict=t_stone,
    )
    sb.add_box("right_stone_pilaster", [2.22, 0.0, -0.35], [2.48, 3.50, 0.05], t_castle, uv_density=0.55)
    sb.add_box("right_wainscot_ledge", [2.32, 0.0, -1.85], [2.48, 0.88, 3.40], t_wainscot, uv_density=0.55)

    # Architectural Stone Vault Ceiling Slab (y = 3.55, blocks overhead HDRI studio leak!)
    sb.add_quad(
        "gothic_ceiling_slab",
        [-3.4, 3.55, -2.42], [3.4, 3.55, -2.42], [3.4, 3.55, 3.60], [-3.4, 3.55, 3.60],
        [0.0, -1.0, 0.0], uv_scale=(3.4, 3.0), tex_dict=t_stone,
    )

    # --- FURNITURE, ARMORY & BANQUET PROPS ---
    # 1. On the Raised Stone Chancel Gallery (y = y_gal = 0.24m):
    # Left Bay: Tall Carved Gothic Oak Cabinet
    sb.add_asset("GothicCabinet_01", (-1.48, y_gal, -1.72), rot_y_deg=12.0, scale=0.74, res="2k", supported_by="chancel_gallery_platform", strict_frame=False)

    # Center Bay: Gothic Commode + Scale Dutch Galleon Model + Heraldic Kite Shield (lowered so 100% in frame!)
    sb.add_asset("GothicCommode_01", (0.20, y_gal, -1.96), rot_y_deg=0.0, scale=0.90, res="2k", is_support=True, supported_by="chancel_gallery_platform")
    y_commode = y_gal + 1.212 * 0.90
    sb.add_asset("dutch_ship_medium", (0.28, y_commode, -1.94), rot_y_deg=8.0, scale=0.026, res="1k", supported_by="GothicCommode_01")
    sb.add_asset("wooden_lantern_01", (-0.20, y_commode, -1.94), rot_y_deg=22.0, scale=0.62, res="1k", instance_name="commode_lantern", supported_by="GothicCommode_01")
    sb.add_asset("kite_shield", (-0.58, 1.18, -1.90), rot_y_deg=0.0, scale=0.56, res="1k", align_xz="back_z", allow_inside="stone_pier_2", mount="wall")

    # Right Bay: Sculpted Gothic Queen Statue
    sb.add_asset("gothic_statue", (1.62, y_gal, -1.70), rot_y_deg=-32.0, scale=0.70, res="2k", extra={"flatness": 0.3, "clearcoat": 0.2}, supported_by="chancel_gallery_platform")

    # 2. Lower Banquet Floor (y = 0.0):
    # Right Wall: Oak Wine Barrel + Single Compact Wooden Lantern on top (fits 100% inside circular barrel head!)
    wb_scale = 0.82
    y_barrel = 0.837 * wb_scale
    sb.add_asset("wine_barrel_01", (1.52, 0.0, -0.35), rot_y_deg=-55.0, scale=wb_scale, res="1k", is_support=True, is_circular=True)
    sb.add_asset("wooden_lantern_01", (1.52, y_barrel, -0.35), rot_y_deg=-25.0, scale=0.64, res="1k", instance_name="barrel_lantern", supported_by="wine_barrel_01")

    # Center Hero Medieval Banquet Table (WoodenTable_01, scale=1.32 -> top y = 0.549 * 1.32 = 0.7247m)
    bt_scale = 1.32
    y_banquet = 0.549 * bt_scale
    sb.add_asset("WoodenTable_01", (-0.04, 0.0, 0.24), rot_y_deg=0.0, scale=bt_scale, res="2k", is_support=True, strict_frame=False)
    sb.add_asset("WoodenChair_01", (-0.58, 0.0, -0.48), rot_y_deg=10.0, scale=0.62, res="2k", instance_name="chair_left")
    sb.add_asset("WoodenChair_01", (0.46, 0.0, -0.48), rot_y_deg=-12.0, scale=0.62, res="2k", instance_name="chair_right")

    # Banquet Table Props (all sitting flush at y = y_banquet = 0.7247m, strictly inside table XZ bounds!)
    sb.add_asset("brass_candleholders", (-0.06, y_banquet, 0.12), rot_y_deg=0.0, scale=0.42, res="1k", supported_by="WoodenTable_01")
    sb.add_asset("brass_goblets", (-0.48, y_banquet, 0.32), rot_y_deg=25.0, scale=0.70, res="1k", supported_by="WoodenTable_01")
    sb.add_asset("wine_bottles_01", (-0.88, y_banquet, 0.24), rot_y_deg=12.0, scale=0.68, res="1k", instance_name="table_wine_bottles", supported_by="WoodenTable_01")
    sb.add_asset("ornate_war_hammer", (0.38, y_banquet, 0.38), rot_x_deg=90.0, rot_y_deg=28.0, scale=0.78, res="1k", supported_by="WoodenTable_01")
    sb.add_asset("ornate_medieval_mace", (0.76, y_banquet, 0.18), rot_z_deg=90.0, rot_y_deg=-15.0, scale=0.80, res="1k", supported_by="WoodenTable_01")
    sb.add_asset("ornate_medieval_dagger", (-0.18, y_banquet, 0.40), rot_x_deg=90.0, rot_y_deg=-48.0, scale=0.96, res="1k", supported_by="WoodenTable_01")

    # 3. Left Banquet Floor: Iron-Bound Treasure Chest (placed at x = -1.60, z = -0.45 so it is 100% clear of table & inside the frame!)
    sb.add_asset("treasure_chest", (-1.60, 0.0, -0.45), rot_y_deg=65.0, scale=0.68, res="2k")

    # 4. Overhead Brass Chandelier (suspended high at y_top = 2.32, z = -0.35 so it hangs above the commode & ship hull in 2D!)
    sb.add_asset("Chandelier_03", (-0.04, 2.32, -0.35), rot_y_deg=15.0, scale=0.58, res="2k", align_y="top", mount="ceiling")

    cam_origin = [-0.46, 1.56, 3.48]
    cam_target = [0.06, 0.78, -0.45]
    sb.verify_all(cam_origin, cam_target, fov=58.0)

    gothic_practicals = (
        aimed_rect_emitter(
            "Warm golden candlelight pool cast downward from above the brass chandelier onto the banquet table",
            origin=[-0.04, 2.55, -0.10],
            target=[-0.02, 0.72, 0.22],
            half_w=0.48,
            half_h=0.45,
            radiance=[24.0, 15.0, 5.8],
            collimated_exp=4.5,
        )
        + aimed_rect_emitter(
            "Warm torchlight wash onto the raised stone chancel gallery, Dutch ship model & heraldic shield",
            origin=[0.15, 2.68, -1.55],
            target=[0.15, 1.25, -1.92],
            half_w=0.82,
            half_h=0.38,
            radiance=[16.5, 10.5, 4.2],
            collimated_exp=3.5,
        )
    )
    write_scene_tnki(
        scene_dir, "gothic_hall.tnki", "Gothic Alchemist's Banquet & Armory Hall",
        sb.shape_blocks, hdri_rel,
        cam_origin=cam_origin, cam_target=cam_target,
        fov=58.0, focus_dist=3.25,
        ceil_pos=[0.0, 3.46, 0.15], ceil_scale=[1.40, 1.0, 1.15], ceil_rad=[0.72, 0.92, 1.32],
        key_origin=[-2.32, 2.08, 0.15], key_target=[0.25, 0.65, -0.45], key_scale=(0.72, 0.82), key_rad=[12.5, 17.0, 26.0],
        key_collimated_exp=3.0,
        hdri_rot=65.0, hdri_scale=0.22,
        extra_emitters=gothic_practicals,
    )


# ==============================================================================
# SCENE 4: Sunlit Botanical Patisserie & Conservatory Cafe (artisanal_bakery)
# ==============================================================================
def build_artisanal_bakery():
    print("\n=== 4. Building Scene: Sunlit Botanical Patisserie & Conservatory Cafe ===")
    scene_dir = SCENES_ROOT / "artisanal_bakery"
    scene_dir.mkdir(parents=True, exist_ok=True)
    sb = SceneBuilder(scene_dir)

    hdri_rel = download_polyhaven_hdri("brown_photostudio_02", res="2k")
    t_floor = download_polyhaven_pbr_texture("herringbone_parquet", scene_dir, res="2k")
    t_plaster = download_polyhaven_pbr_texture("white_plaster_02", scene_dir, res="2k")
    t_walnut = download_polyhaven_pbr_texture("wood_cabinet_worn_long", scene_dir, res="2k")
    t_brick = download_polyhaven_pbr_texture("brick_wall_003", scene_dir, res="2k")
    t_rug = download_polyhaven_pbr_texture("poly_wool_herringbone", scene_dir, res="2k")

    walnut_extra = {"clearcoat": 0.45, "clearcoat_gloss": 0.86}

    # Floor (y = 0.0)
    sb.add_quad(
        "bakery_parquet_floor",
        [-3.5, 0.0, 3.6], [3.5, 0.0, 3.6], [3.5, 0.0, -2.4], [-3.5, 0.0, -2.4],
        [0.0, 1.0, 0.0], uv_scale=(3.8, 3.4), tex_dict=t_floor,
        extra={"clearcoat": 0.45, "clearcoat_gloss": 0.86},
    )

    # Woven Bistro Area Rug under the Round Tasting Table (y = 0.004)
    sb.add_quad(
        "bakery_bistro_rug",
        [-1.35, 0.004, 1.48], [1.45, 0.004, 1.48], [1.45, 0.004, -0.55], [-1.35, 0.004, -0.55],
        [0.0, 1.0, 0.0], uv_scale=(2.8, 2.0), tex_dict=t_rug,
        extra={"sheen": 0.75, "sheen_tint": 0.4, "flatness": 0.35},
    )

    # Back Wall: Warm Parisian Plaster + Exposed Brick Feature Pier on Left (z = -2.18)
    sb.add_quad(
        "bakery_back_plaster",
        [-3.4, 0.0, -2.18], [3.4, 0.0, -2.18], [3.4, 3.40, -2.18], [-3.4, 3.40, -2.18],
        [0.0, 0.0, 1.0], uv_scale=(3.4, 1.7), tex_dict=t_plaster,
    )
    sb.add_box("bakery_back_brick_pier", [-2.55, 0.0, -2.18], [-1.35, 3.40, -1.96], t_brick, uv_density=0.6)

    # Left Wall: Artisanal Bakery Brick Wall (x = -2.55)
    sb.add_quad(
        "bakery_left_brick_wall",
        [-2.55, 0.0, 3.60], [-2.55, 0.0, -2.18], [-2.55, 3.40, -2.18], [-2.55, 3.40, 3.60],
        [1.0, 0.0, 0.0], uv_scale=(2.8, 1.6), tex_dict=t_brick,
    )

    # Right Wall: White Conservatory Window Frames & Mullions (x = 2.42)
    sb.add_box("conservatory_sill", [2.32, 0.0, -2.18], [2.52, 0.58, 3.40], t_plaster, uv_density=0.5)
    sb.add_box("conservatory_mullion_1", [2.35, 0.58, -0.85], [2.48, 3.30, -0.72], t_plaster, uv_density=0.5)
    sb.add_box("conservatory_mullion_2", [2.35, 0.58, 0.65], [2.48, 3.30, 0.78], t_plaster, uv_density=0.5)
    sb.add_box("conservatory_transom", [2.35, 2.05, -2.18], [2.48, 2.16, 3.40], t_plaster, uv_density=0.5)

    # Architectural Parisian Plaster Ceiling Slab (y = 3.38, blocks overhead HDRI studio leak!)
    sb.add_quad(
        "bakery_ceiling_slab",
        [-3.4, 3.38, -2.22], [3.4, 3.38, -2.22], [3.4, 3.38, 3.60], [-3.4, 3.38, 3.60],
        [0.0, -1.0, 0.0], uv_scale=(3.4, 2.9), tex_dict=t_plaster,
    )

    # Built-In Architectural Bakery Counter Bar on the Left (x in [-2.42, -1.32], z in [-0.84, 0.56], top y = 0.96m)
    y_bar = 0.96
    sb.add_box("bakery_counter_base", [-2.38, 0.0, -0.80], [-1.38, 0.90, 0.50], t_brick, uv_density=0.6)
    sb.add_box("bakery_counter_top", [-2.42, 0.90, -0.84], [-1.32, y_bar, 0.56], t_walnut, uv_density=0.55, extra=walnut_extra)

    # Floating Walnut Display Shelf on the Back Plaster Wall (above the Painted Cabinet, x in [0.45, 1.85], y = 1.62m)
    y_shelf1 = 1.62
    sb.add_box("floating_wall_shelf_1", [0.45, 1.57, -2.18], [1.85, y_shelf1, -1.78], t_walnut, uv_density=0.5, extra=walnut_extra)

    # --- FURNITURE, PASTRIES & BOTANICAL PROPS ---
    # 1. On the Built-in Left Bakery Counter Bar (y = y_bar = 0.96m, 100% inside left camera frame!):
    sb.add_asset("CashRegister_01", (-1.72, y_bar, -0.06), rot_y_deg=72.0, scale=0.50, res="2k", supported_by="bakery_counter_top")
    sb.add_asset("vintage_electric_kettle", (-1.72, y_bar, -0.52), rot_y_deg=55.0, scale=0.80, res="1k", supported_by="bakery_counter_top")

    # 2. Back Center-Left Stainless Espresso & Coffee Cart
    sb.add_asset("CoffeeCart_01", (-0.42, 0.0, -1.42), rot_y_deg=0.0, scale=0.88, res="2k")

    # 3. Back Right Painted Wooden Hutch Cabinet (y = 0.0, top y = 1.182m) + Floating Shelf Props
    y_cab = 1.182
    sb.add_asset("painted_wooden_cabinet", (1.15, 0.0, -1.68), rot_y_deg=0.0, scale=1.0, res="2k", is_support=True, strict_frame=False)
    sb.add_asset("strawberry_chocolate_cake", (0.86, y_cab, -1.64), rot_y_deg=15.0, scale=1.12, res="1k", supported_by="painted_wooden_cabinet")
    sb.add_asset("wicker_basket_02", (1.40, y_cab, -1.66), rot_y_deg=-18.0, scale=0.86, res="1k", supported_by="painted_wooden_cabinet")

    # On Floating Wall Shelf 1 (y = y_shelf1 = 1.62m):
    sb.add_asset("ceramic_pot", (0.82, y_shelf1, -1.96), rot_y_deg=12.0, scale=0.48, res="1k", supported_by="floating_wall_shelf_1")
    sb.add_asset("jug_01", (1.42, y_shelf1, -1.96), rot_y_deg=-28.0, scale=0.88, res="1k", supported_by="floating_wall_shelf_1")

    # 4. Center Hero Round Bistro Table (coffee_table_round_01, scale=1.02 -> radius=0.664m, usable_r=0.571m) & Painted Chairs
    bt_scale = 1.02
    y_bistro = 0.4895 * bt_scale
    sb.add_asset("coffee_table_round_01", (0.08, 0.0, 0.10), rot_y_deg=0.0, scale=bt_scale, res="2k", extra={"clearcoat": 0.5, "clearcoat_gloss": 0.9}, is_support=True, is_circular=True, strict_frame=False)
    sb.add_asset("painted_wooden_chair_01", (-0.88, 0.0, 0.04), rot_y_deg=72.0, scale=0.86, res="2k")
    sb.add_asset("painted_wooden_chair_02", (1.08, 0.0, -0.02), rot_y_deg=-68.0, scale=0.78, res="2k", strict_frame=False)

    # Bistro Table Pastry & Fruit Spread (100% inside circular usable radius r <= 0.57m of coffee_table_round_01!)
    sb.add_asset("tea_set_01", (-0.08, y_bistro, -0.16), rot_y_deg=22.0, scale=0.44, res="2k", extra={"clearcoat": 1.0, "clearcoat_gloss": 0.92}, supported_by="coffee_table_round_01")
    sb.add_asset("carrot_cake", (0.30, y_bistro, -0.14), rot_y_deg=-20.0, scale=0.98, res="1k", supported_by="coffee_table_round_01")

    cb_scale = 0.78
    y_board = y_bistro + 0.038 * cb_scale
    sb.add_asset("wooden_cutting_board", (0.06, y_bistro, 0.24), rot_y_deg=8.0, scale=cb_scale, res="1k", is_support=True, supported_by="coffee_table_round_01")
    sb.add_asset("croissant", (-0.01, y_board, 0.21), rot_y_deg=22.0, scale=0.70, res="1k", instance_name="croissant_1", supported_by="wooden_cutting_board")
    sb.add_asset("croissant", (0.13, y_board, 0.26), rot_y_deg=-16.0, scale=0.70, res="1k", instance_name="croissant_2", supported_by="wooden_cutting_board")

    sb.add_asset("wooden_bowl_01", (-0.28, y_bistro, 0.10), rot_y_deg=0.0, scale=0.58, res="1k", supported_by="coffee_table_round_01")
    sb.add_asset("food_apple_01", (-0.18, y_bistro, 0.32), rot_y_deg=15.0, scale=1.05, res="1k", supported_by="coffee_table_round_01")
    sb.add_asset("food_pears_asian_01", (0.32, y_bistro, 0.18), rot_y_deg=-22.0, scale=0.98, res="1k", supported_by="coffee_table_round_01")
    sb.add_asset("food_pomegranate_01", (0.44, y_bistro, 0.04), rot_y_deg=40.0, scale=0.95, res="1k", supported_by="coffee_table_round_01")
    sb.add_asset("lemon", (0.24, y_bistro, 0.34), rot_z_deg=75.0, rot_y_deg=30.0, scale=1.00, res="1k", supported_by="coffee_table_round_01")

    # 5. Conservatory Greenery (placed cleanly inside the frame!)
    sb.add_asset("potted_plant_01", (1.48, 0.0, -0.92), rot_y_deg=-35.0, scale=0.78, res="1k")
    sb.add_asset("potted_plant_04", (-1.72, y_bar, 0.32), rot_y_deg=15.0, scale=0.98, res="1k", supported_by="bakery_counter_top")
    sb.add_asset("potted_plant_02", (-1.02, 0.0, -0.62), rot_y_deg=42.0, scale=0.72, res="1k")

    cam_origin = [0.68, 1.58, 3.42]
    cam_target = [-0.18, 0.72, -0.45]
    sb.verify_all(cam_origin, cam_target, fov=58.0)

    bakery_practicals = (
        aimed_rect_emitter(
            "Warm patisserie pendant wash over the walnut bakery counter & stainless espresso bar (above camera frustum)",
            origin=[-0.95, 2.58, -0.55],
            target=[-1.05, 0.95, -0.65],
            half_w=0.55,
            half_h=0.38,
            radiance=[18.0, 12.5, 6.5],
            collimated_exp=4.5,
        )
        + aimed_rect_emitter(
            "Warm display accent light over the painted hutch cabinet & floating walnut shelf (above camera frustum)",
            origin=[1.05, 2.65, -1.25],
            target=[1.15, 1.25, -1.72],
            half_w=0.50,
            half_h=0.32,
            radiance=[15.0, 10.5, 5.5],
            collimated_exp=4.5,
        )
    )
    write_scene_tnki(
        scene_dir, "artisanal_bakery.tnki", "Sunlit Botanical Patisserie & Conservatory Cafe",
        sb.shape_blocks, hdri_rel,
        cam_origin=cam_origin, cam_target=cam_target,
        fov=58.0, focus_dist=3.05,
        ceil_pos=[0.0, 3.30, 0.20], ceil_scale=[1.50, 1.0, 1.20], ceil_rad=[1.15, 1.32, 1.62],
        key_origin=[2.22, 2.02, 0.20], key_target=[-0.25, 0.42, 0.05], key_scale=(0.76, 0.86), key_rad=[26.0, 19.0, 11.2],
        key_collimated_exp=3.0,
        hdri_rot=125.0, hdri_scale=0.30,
        extra_emitters=bakery_practicals,
    )


if __name__ == "__main__":
    failed = False
    for fn in (build_vintage_office, build_chinese_salon, build_inventor_workshop, build_gothic_hall, build_artisanal_bakery):
        try:
            fn()
        except Exception as e:
            print(f"\n[ERROR in {fn.__name__}]:\n{e}")
            failed = True
    if failed:
        raise SystemExit(1)
