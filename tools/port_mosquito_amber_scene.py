#!/usr/bin/env python3
"""
Download and convert the Khronos PBR 'MosquitoInAmber' scene (CC-BY 4.0, Loïc Norgeot)
into Taranaki (.tnki) format (data/scenes/mosquito_amber/mosquito_amber.tnki), showcasing
volumetric Beer-Lambert absorption & forward scattering (pathvol + homogeneous + hg)
with a textured & normal-mapped prehistoric mosquito suspended inside Baltic Amber.
"""
import json
import math
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import numpy as np

BASE_URL = "https://raw.githubusercontent.com/KhronosGroup/glTF-Sample-Assets/main/Models/MosquitoInAmber/glTF"
SCENE_DIR = Path("data/scenes/mosquito_amber")


def download_file(url: str, dest: Path):
    if dest.exists() and dest.stat().st_size > 0:
        return
    dest.parent.mkdir(parents=True, exist_ok=True)
    req = urllib.request.Request(url, headers={"User-Agent": "Taranaki-Scene-Importer/1.0"})
    with urllib.request.urlopen(req, timeout=60) as resp:
        dest.write_bytes(resp.read())


def get_accessor_array(gltf: dict, bin_bytes: bytes, acc_idx: int) -> np.ndarray:
    acc = gltf["accessors"][acc_idx]
    bv = gltf["bufferViews"][acc["bufferView"]]
    offset = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
    count = acc["count"]
    ctype = acc["componentType"]
    atype = acc["type"]

    num_comp = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[atype]
    dtype_map = {5121: np.uint8, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
    dt = np.dtype(dtype_map[ctype])
    elem_size = dt.itemsize * num_comp
    stride = bv.get("byteStride", elem_size)

    if stride == elem_size:
        arr = np.frombuffer(bin_bytes, dtype=dt, count=count * num_comp, offset=offset)
        return arr.reshape((count, num_comp)) if num_comp > 1 else arr
    else:
        out = np.empty((count, num_comp), dtype=dt)
        for i in range(count):
            row_off = offset + i * stride
            out[i] = np.frombuffer(bin_bytes, dtype=dt, count=num_comp, offset=row_off)
        return out if num_comp > 1 else out[:, 0]


def quat_to_mat4(q):
    x, y, z, w = q
    return np.array([
        [1 - 2*(y*y + z*z), 2*(x*y - z*w),     2*(x*z + y*w),     0.0],
        [2*(x*y + z*w),     1 - 2*(x*x + z*z), 2*(y*z - x*w),     0.0],
        [2*(x*z - y*w),     2*(y*z + x*w),     1 - 2*(x*x + y*y), 0.0],
        [0.0,               0.0,               0.0,               1.0],
    ], dtype=np.float64)


def node_local_matrix(node: dict) -> np.ndarray:
    if "matrix" in node:
        # glTF matrices are column-major
        return np.array(node["matrix"], dtype=np.float64).reshape((4, 4)).T
    M = np.eye(4, dtype=np.float64)
    if "scale" in node:
        s = node["scale"]
        S = np.diag([s[0], s[1], s[2], 1.0])
        M = S @ M
    if "rotation" in node:
        R = quat_to_mat4(node["rotation"])
        M = R @ M
    if "translation" in node:
        t = node["translation"]
        T = np.eye(4, dtype=np.float64)
        T[:3, 3] = t
        M = T @ M
    return M


def build_mosquito_amber(spp: int = 1024):
    meshes_dir = SCENE_DIR / "meshes"
    tex_dir = SCENE_DIR / "textures"
    meshes_dir.mkdir(parents=True, exist_ok=True)
    tex_dir.mkdir(parents=True, exist_ok=True)

    hdri_path = Path("data/textures/brown_photostudio_02_2k.hdr")
    if not hdri_path.exists():
        print("Downloading CC0 studio HDRI (brown_photostudio_02_2k.hdr) from Poly Haven...")
        download_file(
            "https://dl.polyhaven.org/file/ph-assets/HDRIs/hdr/2k/brown_photostudio_02_2k.hdr",
            hdri_path,
        )

    gltf_path = SCENE_DIR / "MosquitoInAmber.gltf"
    bin_path = SCENE_DIR / "MosquitoInAmber.bin"
    print("Downloading MosquitoInAmber.gltf and MosquitoInAmber.bin...")
    download_file(f"{BASE_URL}/MosquitoInAmber.gltf", gltf_path)
    download_file(f"{BASE_URL}/MosquitoInAmber.bin", bin_path)

    gltf = json.loads(gltf_path.read_text(encoding="utf-8"))
    bin_bytes = bin_path.read_bytes()

    # Only need mosquito basecolor (MosquitoInAmber3.jpg) and normal map (MosquitoInAmber4.jpg)
    needed_uris = ["MosquitoInAmber3.jpg", "MosquitoInAmber4.jpg"]
    with ThreadPoolExecutor(max_workers=4) as ex:
        list(ex.map(lambda u: download_file(f"{BASE_URL}/{u}", tex_dir / u), needed_uris))

    # Traverse scene graph to gather world matrices for each mesh
    nodes = gltf["nodes"]
    mesh_world_mats = {}

    def walk(n_idx, parent_mat):
        node = nodes[n_idx]
        w_mat = parent_mat @ node_local_matrix(node)
        if "mesh" in node:
            mesh_world_mats[node["mesh"]] = w_mat
        for ch in node.get("children", []):
            walk(ch, w_mat)

    root_nodes = gltf["scenes"][gltf.get("scene", 0)]["nodes"]
    for rn in root_nodes:
        walk(rn, np.eye(4, dtype=np.float64))

    # Extract all 3 meshes in world space
    extracted = {}
    mesh_names = {0: "amber", 1: "eclats", 2: "mosquito"}
    for m_idx, short_name in mesh_names.items():
        w_mat = mesh_world_mats[m_idx]
        lin = w_mat[:3, :3]
        nrm_mat = np.linalg.inv(lin).T
        trans = w_mat[:3, 3]
        prim = gltf["meshes"][m_idx]["primitives"][0]
        attrs = prim["attributes"]
        pos = get_accessor_array(gltf, bin_bytes, attrs["POSITION"]).astype(np.float64)
        pos = (pos @ lin.T) + trans
        nrm = get_accessor_array(gltf, bin_bytes, attrs["NORMAL"]).astype(np.float64) if "NORMAL" in attrs else None
        if nrm is not None:
            nrm = nrm @ nrm_mat.T
            norms = np.linalg.norm(nrm, axis=1, keepdims=True)
            nrm = nrm / np.maximum(norms, 1e-12)
        uv = get_accessor_array(gltf, bin_bytes, attrs["TEXCOORD_0"]).astype(np.float64) if "TEXCOORD_0" in attrs else None
        if uv is not None:
            uv = uv.copy()
            uv[:, 1] = 1.0 - uv[:, 1]
        idx = get_accessor_array(gltf, bin_bytes, prim["indices"]).reshape((-1, 3)).copy()
        if np.linalg.det(lin) < 0.0:
            idx = idx[:, [0, 2, 1]]
        extracted[short_name] = [pos, nrm, uv, idx]

    # Normalize based on amber outer shell so amber width is ~0.22m and rests at y = 0.018 (top of specimen plinth)
    amber_pos = extracted["amber"][0]
    a_min = amber_pos.min(axis=0)
    a_max = amber_pos.max(axis=0)
    span = a_max - a_min
    print("Raw world amber spans:", np.round(span, 4))
    scale = 0.22 / max(span[0], span[2])
    center_xz = 0.5 * (a_min + a_max)

    # Rotate slightly around Y so the mosquito side profile faces camera heroically
    ang = math.radians(18.0)
    ry = np.array([[math.cos(ang), 0.0, math.sin(ang)], [0.0, 1.0, 0.0], [-math.sin(ang), 0.0, math.cos(ang)]])

    plinth_top_y = 0.024
    y_shift = None

    # First pass compute scale/rotation on amber to get exact min_y
    for short_name in ("amber", "eclats", "mosquito"):
        pos, nrm, uv, idx = extracted[short_name]
        pos = pos.copy()
        pos[:, 0] -= center_xz[0]
        pos[:, 2] -= center_xz[2]
        pos = (pos * scale) @ ry.T
        if nrm is not None:
            nrm = nrm @ ry.T
        if short_name == "amber":
            y_shift = plinth_top_y + 0.0002 - pos[:, 1].min()
        extracted[short_name][0] = pos
        extracted[short_name][1] = nrm

    for short_name in ("amber", "eclats", "mosquito"):
        pos, nrm, uv, idx = extracted[short_name]
        pos[:, 1] += y_shift

        # Check signed volume for amber to guarantee outward geometric normals
        if short_name == "amber":
            pc = pos - pos.mean(axis=0)
            v0, v1, v2 = pc[idx[:, 0]], pc[idx[:, 1]], pc[idx[:, 2]]
            vol = np.sum(np.einsum("ij,ij->i", v0, np.cross(v1, v2))) / 6.0
            print(f"amber signed volume: {vol:.6g}, bounds: {np.round(pos.min(0), 4)} .. {np.round(pos.max(0), 4)}")
            if vol < 0.0:
                idx = idx[:, [0, 2, 1]]

        if short_name == "mosquito":
            print(f"mosquito bounds: {np.round(pos.min(0), 4)} .. {np.round(pos.max(0), 4)}")

        obj_path = meshes_dir / f"{short_name}.obj"
        lines = [f"# MosquitoInAmber - {short_name}\n"]
        for v in pos:
            lines.append(f"v {v[0]:.6f} {v[1]:.6f} {v[2]:.6f}\n")
        if uv is not None:
            for t in uv:
                lines.append(f"vt {t[0]:.6f} {t[1]:.6f}\n")
        if nrm is not None:
            for n in nrm:
                lines.append(f"vn {n[0]:.6f} {n[1]:.6f} {n[2]:.6f}\n")
        has_uv = uv is not None
        has_n = nrm is not None
        for tri in idx:
            i0, i1, i2 = int(tri[0]) + 1, int(tri[1]) + 1, int(tri[2]) + 1
            if has_uv and has_n:
                lines.append(f"f {i0}/{i0}/{i0} {i1}/{i1}/{i1} {i2}/{i2}/{i2}\n")
            elif has_uv:
                lines.append(f"f {i0}/{i0} {i1}/{i1} {i2}/{i2}\n")
            elif has_n:
                lines.append(f"f {i0}//{i0} {i1}//{i1} {i2}//{i2}\n")
            else:
                lines.append(f"f {i0} {i1} {i2}\n")
        obj_path.write_text("".join(lines), encoding="utf-8")

    # Build octagonal/cylinder dark slate specimen coaster + brushed brass bezel ring + smooth studio cyclorama
    build_specimen_base(meshes_dir)

    a_pos = extracted["amber"][0]
    m_pos = extracted["mosquito"][0]
    a_center = 0.5 * (a_pos.min(axis=0) + a_pos.max(axis=0))
    m_center = 0.5 * (m_pos.min(axis=0) + m_pos.max(axis=0))
    look_target = [a_center[0], a_center[1] - 0.008, a_center[2]]
    cam_origin = [0.05, 0.255, 0.90]
    focus_d = math.sqrt(
        (cam_origin[0] - m_center[0]) ** 2
        + (cam_origin[1] - m_center[1]) ** 2
        + (cam_origin[2] - m_center[2]) ** 2
    )

    tnki = f"""# Prehistoric Mosquito in Volumetric Baltic Amber (Khronos MosquitoInAmber CC-BY 4.0, Loïc Norgeot)
name = "Mosquito in Baltic Amber - Volumetric Absorption & Scattering"

[sampler]
type = "independent"
samples_per_pixel = {spp}
samples_per_progression = 16

[integrator]
type = "pathvol"
max_depth = 32
rr_start_depth = 8
envmap_visible = false

[sensor]
type = "thinlens"
fov = 27.5
aperture = 0.0032
focus_dist = {focus_d:.5f}
to_world = [
  {{ type = "lookat", origin = [{cam_origin[0]:.4f}, {cam_origin[1]:.4f}, {cam_origin[2]:.4f}], target = [{look_target[0]:.4f}, {look_target[1]:.4f}, {look_target[2]:.4f}], up = [0.0, 1.0, 0.0] }}
]

[sensor.film]
width = 1024
height = 576

[sensor.film.filter]
type = "gaussian"

[accel]
type = "bvh"

# Warm museum travertine-walnut cove (illuminated softly behind the amber so refracted rays silhouette the entire mosquito!)
[[accel.shapes]]
type = "obj"
name = "StudioCove"
filename = "meshes/studio_cove.obj"
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.075, 0.062, 0.050]

# Softly glowing warm museum trans-illuminator panel behind the amber (out of direct camera sight behind the gem,
# or gentle warm parchment backdrop glow so upper & middle amber glow evenly around the mosquito!)
[[accel.shapes]]
type = "rectangle"
name = "RearAmberGlowDiffuser"
to_world = [
  {{ type = "scaling", scale = [0.066, 1.0, 0.066] }},
  {{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = 90.0 }},
  {{ type = "translation", translate = [0.006, 0.138, -0.135] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
  radiance = [4.6, 3.7, 2.5]

# Polished dark slate specimen disc
[[accel.shapes]]
type = "obj"
name = "SpecimenSlateDisc"
filename = "meshes/specimen_disc.obj"
  [accel.shapes.bsdf]
  type = "roughplastic"
  distribution = "ggx"
  alpha = 0.12
  int_ior = 1.54
  ext_ior = 1.0
  albedo = [0.042, 0.040, 0.044]

# Brushed antique brass specimen bezel ring
[[accel.shapes]]
type = "obj"
name = "BrassBezelRing"
filename = "meshes/brass_ring.obj"
  [accel.shapes.bsdf]
  type = "roughconductor"
  distribution = "ggx"
  alpha = [0.12, 0.12]
  eta = [0.18, 0.42, 1.37]
  kappa = [3.42, 2.35, 1.77]

# Outer Baltic Amber gemstone with Beer-Lambert cognac absorption & warm resin forward scattering
[[accel.shapes]]
type = "obj"
name = "BalticAmberGem"
filename = "meshes/amber.obj"
  [accel.shapes.bsdf]
  type = "roughdielectric"
  distribution = "ggx"
  alpha = [0.022, 0.022]
  int_ior = 1.55
  ext_ior = 1.000277
  [accel.shapes.medium]
  type = "homogeneous"
  mu_a = [1.25, 7.6, 32.0]
  mu_s = [0.35, 0.26, 0.14]
    [accel.shapes.medium.phase_function]
    type = "hg"
    g = 0.85

# Sparkling internal resin fractures & air inclusions
[[accel.shapes]]
type = "obj"
name = "AmberInclusions"
filename = "meshes/eclats.obj"
  [accel.shapes.bsdf]
  type = "dielectric"
  int_ior = 1.000277
  ext_ior = 1.55

# Prehistoric 3D Mosquito suspended inside the amber
[[accel.shapes]]
type = "obj"
name = "PrehistoricMosquito"
filename = "meshes/mosquito.obj"
  [accel.shapes.bsdf]
  type = "normalmap"
    [accel.shapes.bsdf.bitmap]
    type = "bitmap"
    filename = "textures/MosquitoInAmber4.jpg"
    raw = true
    [accel.shapes.bsdf.bsdf]
    type = "principled"
    roughness = 0.55
    specular = 0.45
      [accel.shapes.bsdf.bsdf.albedo]
      type = "bitmap"
      filename = "textures/MosquitoInAmber3.jpg"

# Wide, uniform warm trans-illumination softbox strictly above camera frustum (avoids small bright lens hotspot!)
[[accel.shapes]]
type = "rectangle"
name = "AmberBacklightSoftbox"
to_world = [
  {{ type = "scaling", scale = [0.85, 1.0, 0.35] }},
  {{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = 140.0 }},
  {{ type = "translation", translate = [0.0, 0.72, -0.35] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
  radiance = [3.6, 3.1, 2.4]

# Overhead studio key softbox for crisp gemstone highlights
[[accel.shapes]]
type = "rectangle"
name = "OverheadGemSoftbox"
to_world = [
  {{ type = "scaling", scale = [0.55, 1.0, 0.35] }},
  {{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = 180.0 }},
  {{ type = "translation", translate = [-0.04, 0.75, 0.14] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
  radiance = [3.8, 3.7, 3.6]

# Front-right fill softbox strictly outside right camera frustum
[[accel.shapes]]
type = "rectangle"
name = "FrontMosquitoFill"
to_world = [
  {{ type = "scaling", scale = [0.35, 1.0, 0.32] }},
  {{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = 108.0 }},
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = -38.0 }},
  {{ type = "translation", translate = [0.72, 0.32, 0.44] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
  radiance = [3.2, 3.1, 3.0]

[[emitter]]
type = "environment"
filename = "../../textures/brown_photostudio_02_2k.hdr"
rescale = 0.16
"""
    tnki_path = SCENE_DIR / "mosquito_amber.tnki"
    tnki_path.write_text(tnki, encoding="utf-8")
    print(f"Successfully wrote {tnki_path}!")


def build_specimen_base(meshes_dir: Path):
    # Cylinder disc (r=0.145, y=0..0.024) + brass outer bezel ring (r=0.145..0.153, y=0..0.020)
    segs = 64
    dv, dn, df = [], [], []
    r = 0.145
    y0, y1 = 0.0, 0.024
    # Top cap
    dv.append((0.0, y1, 0.0))
    dn.append((0.0, 1.0, 0.0))
    for i in range(segs):
        a = 2.0 * math.pi * i / segs
        dv.append((r * math.cos(a), y1, r * math.sin(a)))
        dn.append((0.0, 1.0, 0.0))
    for i in range(segs):
        i0 = 2 + i
        i1 = 2 + ((i + 1) % segs)
        df.append((1, i1, i0))
    # Side wall
    base = len(dv) + 1
    for i in range(segs):
        a = 2.0 * math.pi * i / segs
        cx, cz = math.cos(a), math.sin(a)
        dv.append((r * cx, y0, r * cz))
        dn.append((cx, 0.0, cz))
        dv.append((r * cx, y1, r * cz))
        dn.append((cx, 0.0, cz))
    for i in range(segs):
        b0 = base + 2 * i
        b1 = base + 2 * ((i + 1) % segs)
        df.append((b0, b0 + 1, b1 + 1))
        df.append((b0, b1 + 1, b1))
    write_obj_vn(dv, dn, df, meshes_dir / "specimen_disc.obj")

    # Brass outer bezel ring (annulus r_in=0.1452, r_out=0.154, y=0..0.019)
    rv, rn, rf = [], [], []
    ri, ro = 0.1452, 0.154
    ry1 = 0.019
    for i in range(segs):
        a = 2.0 * math.pi * i / segs
        cx, cz = math.cos(a), math.sin(a)
        rv.append((ri * cx, ry1, ri * cz))
        rn.append((0.0, 1.0, 0.0))
        rv.append((ro * cx, ry1, ro * cz))
        rn.append((0.0, 1.0, 0.0))
    for i in range(segs):
        b0 = 1 + 2 * i
        b1 = 1 + 2 * ((i + 1) % segs)
        rf.append((b0, b1 + 1, b0 + 1))
        rf.append((b0, b1, b1 + 1))
    base = len(rv) + 1
    for i in range(segs):
        a = 2.0 * math.pi * i / segs
        cx, cz = math.cos(a), math.sin(a)
        rv.append((ro * cx, 0.0, ro * cz))
        rn.append((cx, 0.0, cz))
        rv.append((ro * cx, ry1, ro * cz))
        rn.append((cx, 0.0, cz))
    for i in range(segs):
        b0 = base + 2 * i
        b1 = base + 2 * ((i + 1) % segs)
        rf.append((b0, b0 + 1, b1 + 1))
        rf.append((b0, b1 + 1, b1))
    write_obj_vn(rv, rn, rf, meshes_dir / "brass_ring.obj")

    # Studio cove
    cv, cn, cf = [], [], []
    w_half = 1.4
    z_front = 1.2
    z_curve = -0.32
    rad = 0.38
    y_top = 1.2
    n_arc = 18
    prof = [(z_front, 0.0, 0.0, 1.0), (z_curve, 0.0, 0.0, 1.0)]
    for i in range(1, n_arc + 1):
        th = (math.pi / 2.0) * (i / n_arc)
        z = z_curve - rad * math.sin(th)
        y = rad * (1.0 - math.cos(th))
        prof.append((z, y, math.sin(th), math.cos(th)))
    prof.append((z_curve - rad, y_top, 1.0, 0.0))
    for z, y, nz, ny in prof:
        cv.append((-w_half, y, z))
        cn.append((0.0, ny, nz))
        cv.append((w_half, y, z))
        cn.append((0.0, ny, nz))
    for i in range(len(prof) - 1):
        b = 2 * i + 1
        cf.append((b, b + 1, b + 3))
        cf.append((b, b + 3, b + 2))
    write_obj_vn(cv, cn, cf, meshes_dir / "studio_cove.obj")


def write_obj_vn(verts, norms, faces, path: Path):
    lines = []
    for x, y, z in verts:
        lines.append(f"v {x:.6f} {y:.6f} {z:.6f}\n")
    for nx, ny, nz in norms:
        lines.append(f"vn {nx:.6f} {ny:.6f} {nz:.6f}\n")
    for i0, i1, i2 in faces:
        lines.append(f"f {i0}//{i0} {i1}//{i1} {i2}//{i2}\n")
    path.write_text("".join(lines), encoding="utf-8")


if __name__ == "__main__":
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument("--spp", type=int, default=1024)
    args = ap.parse_args()
    build_mosquito_amber(args.spp)
