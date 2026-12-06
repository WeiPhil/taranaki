#!/usr/bin/env python3
"""
Builds the 'Imperial Jade Dragon & Translucent Sculptures' volumetric subsurface scattering
showcase scene (data/scenes/subsurface_jade/subsurface_jade.tnki) for Taranaki.

Downloads the watertight Stanford 3D scan meshes (Asian Dragon, Lucy, Happy Buddha) from
common-3d-test-models if not already cached, normalizes & orients them (+Y up, y_min = 0),
verifies outward geometric triangle normals, computes smooth area-weighted vertex normals,
and constructs a dark basalt & brushed-brass museum gallery stage with warm golden rim
backlighting and studio softboxes.
"""
import argparse
import math
import os
import urllib.request
import numpy as np

SCENE_DIR = os.path.join("data", "scenes", "subsurface_jade")
RAW_DIR = os.path.join(SCENE_DIR, "meshes_raw")
MESH_DIR = os.path.join(SCENE_DIR, "meshes")

RAW_URLS = {
    "xyzrgb_dragon.obj": "https://raw.githubusercontent.com/alecjacobson/common-3d-test-models/master/data/xyzrgb_dragon.obj",
    "lucy.obj": "https://raw.githubusercontent.com/alecjacobson/common-3d-test-models/master/data/lucy.obj",
    "happy.obj": "https://raw.githubusercontent.com/alecjacobson/common-3d-test-models/master/data/happy.obj",
}


def load_raw_obj(path):
    vs = []
    fs = []
    with open(path, "r", encoding="utf-8", errors="ignore") as f:
        for line in f:
            if line.startswith("v "):
                parts = line.split()
                vs.append([float(parts[1]), float(parts[2]), float(parts[3])])
            elif line.startswith("f "):
                parts = line.split()[1:]
                idx = [int(p.split("/")[0]) - 1 for p in parts]
                for i in range(1, len(idx) - 1):
                    fs.append([idx[0], idx[i], idx[i + 1]])
    return np.array(vs, dtype=np.float64), np.array(fs, dtype=np.int32)


def rotate_x(V, deg):
    rad = math.radians(deg)
    c, s = math.cos(rad), math.sin(rad)
    R = np.array([[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]], dtype=np.float64)
    return V @ R.T


def rotate_y(V, deg):
    rad = math.radians(deg)
    c, s = math.cos(rad), math.sin(rad)
    R = np.array([[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]], dtype=np.float64)
    return V @ R.T


def write_smooth_obj(V, F, out_path):
    Vc = V - V.mean(axis=0)
    v0, v1, v2 = Vc[F[:, 0]], Vc[F[:, 1]], Vc[F[:, 2]]
    vol = np.sum(np.einsum("ij,ij->i", v0, np.cross(v1, v2))) / 6.0
    if vol < 0.0:
        F = F[:, [0, 2, 1]]
        v0, v1, v2 = Vc[F[:, 0]], Vc[F[:, 1]], Vc[F[:, 2]]

    fn = np.cross(v1 - v0, v2 - v0)
    vn = np.zeros_like(V)
    np.add.at(vn, F[:, 0], fn)
    np.add.at(vn, F[:, 1], fn)
    np.add.at(vn, F[:, 2], fn)
    norms = np.linalg.norm(vn, axis=1, keepdims=True)
    vn = np.where(norms > 1e-12, vn / np.maximum(norms, 1e-12), np.array([0.0, 1.0, 0.0]))

    os.makedirs(os.path.dirname(out_path), exist_ok=True)
    lines = ["# Normalized watertight SSS sculpture with smooth vertex normals\n"]
    for x, y, z in V:
        lines.append(f"v {x:.6f} {y:.6f} {z:.6f}\n")
    for nx, ny, nz in vn:
        lines.append(f"vn {nx:.6f} {ny:.6f} {nz:.6f}\n")
    for i0, i1, i2 in F + 1:
        lines.append(f"f {i0}//{i0} {i1}//{i1} {i2}//{i2}\n")
    with open(out_path, "w", encoding="utf-8") as f:
        f.writelines(lines)


def add_box(verts, norms, faces, cx, y0, cz, sx, sy, sz):
    """Adds an outward-wound axis-aligned box [cx-sx..cx+sx] x [y0..y0+sy] x [cz-sz..cz+sz]."""
    x0, x1 = cx - sx, cx + sx
    y1 = y0 + sy
    z0, z1 = cz - sz, cz + sz
    quads = [
        ([(x0, y1, z1), (x1, y1, z1), (x1, y1, z0), (x0, y1, z0)], (0.0, 1.0, 0.0)),
        ([(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)], (0.0, -1.0, 0.0)),
        ([(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)], (0.0, 0.0, 1.0)),
        ([(x1, y0, z0), (x0, y0, z0), (x0, y1, z0), (x1, y1, z0)], (0.0, 0.0, -1.0)),
        ([(x1, y0, z1), (x1, y0, z0), (x1, y1, z0), (x1, y1, z1)], (1.0, 0.0, 0.0)),
        ([(x0, y0, z0), (x0, y0, z1), (x0, y1, z1), (x0, y1, z0)], (-1.0, 0.0, 0.0)),
    ]
    for qv, qn in quads:
        base = len(verts) + 1
        for p in qv:
            verts.append(p)
            norms.append(qn)
        faces.append((base, base + 1, base + 2))
        faces.append((base, base + 2, base + 3))


def add_perimeter_band(verts, norms, faces, cx, y0, cz, sx, sy, sz, t=0.005):
    """Adds 4 thin brass perimeter trim bars around the sides of a plinth without covering its top."""
    # Front & back bars
    add_box(verts, norms, faces, cx, y0, cz + sz + 0.5 * t, sx + t, sy, 0.5 * t)
    add_box(verts, norms, faces, cx, y0, cz - sz - 0.5 * t, sx + t, sy, 0.5 * t)
    # Left & right bars
    add_box(verts, norms, faces, cx - sx - 0.5 * t, y0, cz, 0.5 * t, sy, sz)
    add_box(verts, norms, faces, cx + sx + 0.5 * t, y0, cz, 0.5 * t, sy, sz)


def write_simple_obj(verts, norms, faces, out_path):
    os.makedirs(os.path.dirname(out_path), exist_ok=True)
    with open(out_path, "w", encoding="utf-8") as f:
        for x, y, z in verts:
            f.write(f"v {x:.6f} {y:.6f} {z:.6f}\n")
        for nx, ny, nz in norms:
            f.write(f"vn {nx:.6f} {ny:.6f} {nz:.6f}\n")
        for i0, i1, i2 in faces:
            f.write(f"f {i0}//{i0} {i1}//{i1} {i2}//{i2}\n")


def build_cyclorama_obj(out_path):
    verts, norms, faces = [], [], []
    width_half = 4.2
    z_front = 3.8
    z_curve_start = -0.85
    radius = 0.90
    y_top = 3.4
    n_arc = 22

    profile = [(z_front, 0.0, 0.0, 1.0), (z_curve_start, 0.0, 0.0, 1.0)]
    for i in range(1, n_arc + 1):
        theta = (math.pi / 2.0) * (i / n_arc)
        z = z_curve_start - radius * math.sin(theta)
        y = radius * (1.0 - math.cos(theta))
        ny = math.cos(theta)
        nz = math.sin(theta)
        profile.append((z, y, nz, ny))
    profile.append((z_curve_start - radius, y_top, 1.0, 0.0))

    for z, y, nz, ny in profile:
        verts.append((-width_half, y, z))
        norms.append((0.0, ny, nz))
        verts.append((width_half, y, z))
        norms.append((0.0, ny, nz))

    for i in range(len(profile) - 1):
        b = 2 * i + 1
        faces.append((b, b + 1, b + 3))
        faces.append((b, b + 3, b + 2))
    write_simple_obj(verts, norms, faces, out_path)


def normalize_statue(V, target_height, rx_deg=0.0, ry_deg=0.0):
    if abs(rx_deg) > 1e-6:
        V = rotate_x(V, rx_deg)
    if abs(ry_deg) > 1e-6:
        V = rotate_y(V, ry_deg)
    vmin = V.min(axis=0)
    vmax = V.max(axis=0)
    scale = target_height / (vmax[1] - vmin[1])
    V = V * scale
    vmin = V.min(axis=0)
    vmax = V.max(axis=0)
    cx = 0.5 * (vmin[0] + vmax[0])
    cz = 0.5 * (vmin[2] + vmax[2])
    V[:, 0] -= cx
    V[:, 1] -= vmin[1]
    V[:, 2] -= cz
    return V


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--spp", type=int, default=1024)
    args = ap.parse_args()
    os.makedirs(MESH_DIR, exist_ok=True)
    os.makedirs(RAW_DIR, exist_ok=True)

    hdri_path = os.path.join("data", "textures", "brown_photostudio_02_2k.hdr")
    if not os.path.exists(hdri_path):
        os.makedirs(os.path.dirname(hdri_path), exist_ok=True)
        print("Downloading CC0 studio HDRI (brown_photostudio_02_2k.hdr) from Poly Haven...")
        req = urllib.request.Request(
            "https://dl.polyhaven.org/file/ph-assets/HDRIs/hdr/2k/brown_photostudio_02_2k.hdr",
            headers={"User-Agent": "Taranaki-Scene-Importer/1.0"},
        )
        with urllib.request.urlopen(req, timeout=60) as resp:
            with open(hdri_path, "wb") as hf:
                hf.write(resp.read())

    raw_paths = {}
    for fn, url in RAW_URLS.items():
        existing_in_mesh = os.path.join(MESH_DIR, fn)
        raw_p = os.path.join(RAW_DIR, fn)
        if os.path.exists(existing_in_mesh) and not os.path.exists(raw_p):
            os.replace(existing_in_mesh, raw_p)
        elif not os.path.exists(raw_p):
            print(f"Downloading {fn}...")
            urllib.request.urlretrieve(url, raw_p)
        raw_paths[fn] = raw_p

    # 1. Centerpiece: Imperial Emerald Jade Asian Dragon (height = 0.42m, width ~ 0.74m)
    print("Processing Jade Asian Dragon...")
    Vd, Fd = load_raw_obj(raw_paths["xyzrgb_dragon.obj"])
    Vd = normalize_statue(Vd, target_height=0.44, rx_deg=0.0, ry_deg=0.0)
    # Remove the 123-vertex downward scan-stand spike below y=0.0852 so all 4 paws sit flush on the dais
    Vd[:, 1] = np.maximum(Vd[:, 1], 0.0852)
    Vd = normalize_statue(Vd, target_height=0.42, rx_deg=0.0, ry_deg=-16.0)
    Vd[:, 1] += 0.0802  # Rest directly on dark basalt dais top y = 0.080
    Vd[:, 2] += 0.04
    write_smooth_obj(Vd, Fd, os.path.join(MESH_DIR, "jade_dragon.obj"))
    print("  jade_dragon bounds:", np.round(Vd.min(0), 3), np.round(Vd.max(0), 3))

    # 2. Left: Translucent Honey-Amber / Beeswax Winged Angel Lucy (height = 0.58m)
    print("Processing Honey-Amber Lucy...")
    Vl, Fl = load_raw_obj(raw_paths["lucy.obj"])
    # Face toward camera/center (-152 deg around Y)
    Vl = normalize_statue(Vl, target_height=0.58, rx_deg=-90.0, ry_deg=-152.0)
    Vl[:, 0] -= 0.56
    Vl[:, 1] += 0.0502  # Rest directly on left basalt plinth top y = 0.050
    Vl[:, 2] -= 0.10
    write_smooth_obj(Vl, Fl, os.path.join(MESH_DIR, "amber_lucy.obj"))
    print("  amber_lucy bounds:", np.round(Vl.min(0), 3), np.round(Vl.max(0), 3))

    # 3. Right: Translucent Blush Rose-Quartz Happy Buddha (height = 0.54m)
    print("Processing Rose-Quartz Happy Buddha...")
    Vb, Fb = load_raw_obj(raw_paths["happy.obj"])
    # Face toward camera/center (+158 deg around Y)
    Vb = normalize_statue(Vb, target_height=0.54, rx_deg=0.0, ry_deg=158.0)
    Vb[:, 0] += 0.56
    Vb[:, 1] += 0.0502  # Rest directly on right basalt plinth top y = 0.050
    Vb[:, 2] -= 0.10
    write_smooth_obj(Vb, Fb, os.path.join(MESH_DIR, "rosequartz_buddha.obj"))
    print("  rosequartz_buddha bounds:", np.round(Vb.min(0), 3), np.round(Vb.max(0), 3))

    # 4. Museum Dark Basalt Stepped Plinths & Perimeter Brushed Brass Trim Bands
    p_v, p_n, p_f = [], [], []
    b_v, b_n, b_f = [], [], []

    # Wide gallery base slab (y = 0.000 .. 0.030)
    add_box(p_v, p_n, p_f, 0.0, 0.0, -0.04, 0.92, 0.030, 0.40)
    add_perimeter_band(b_v, b_n, b_f, 0.0, 0.023, -0.04, 0.92, 0.007, 0.40, t=0.006)

    # Center raised dais for Jade Dragon (y = 0.030 .. 0.080)
    add_box(p_v, p_n, p_f, 0.0, 0.030, 0.04, 0.40, 0.050, 0.25)
    add_perimeter_band(b_v, b_n, b_f, 0.0, 0.072, 0.04, 0.40, 0.008, 0.25, t=0.006)

    # Left plinth for Honey-Amber Lucy (y = 0.030 .. 0.050)
    add_box(p_v, p_n, p_f, -0.56, 0.030, -0.10, 0.21, 0.020, 0.19)
    add_perimeter_band(b_v, b_n, b_f, -0.56, 0.044, -0.10, 0.21, 0.006, 0.19, t=0.005)

    # Right plinth for Rose-Quartz Buddha (y = 0.030 .. 0.050)
    add_box(p_v, p_n, p_f, 0.56, 0.030, -0.10, 0.19, 0.020, 0.18)
    add_perimeter_band(b_v, b_n, b_f, 0.56, 0.044, -0.10, 0.19, 0.006, 0.18, t=0.005)

    write_simple_obj(p_v, p_n, p_f, os.path.join(MESH_DIR, "gallery_plinth.obj"))
    write_simple_obj(b_v, b_n, b_f, os.path.join(MESH_DIR, "brass_trim.obj"))
    build_cyclorama_obj(os.path.join(MESH_DIR, "cyclorama.obj"))

    tnki = f"""# Imperial Jade Dragon, Honey-Amber Angel & Rose-Quartz Buddha (Volumetric Subsurface Scattering)
name = "Subsurface Scattering - Jade, Amber & Rose Quartz Triptych"

[sampler]
type = "independent"
samples_per_pixel = {args.spp}
samples_per_progression = 16

[integrator]
type = "pathvol"
max_depth = 64
rr_start_depth = 8
envmap_visible = false

[sensor]
type = "thinlens"
fov = 31.5
aperture = 0.0065
focus_dist = 2.64
to_world = [
  {{ type = "lookat", origin = [0.0, 0.46, 2.64], target = [0.0, 0.29, -0.04], up = [0.0, 1.0, 0.0] }}
]

[sensor.film]
width = 1024
height = 576

[sensor.film.filter]
type = "gaussian"

[accel]
type = "bvh"

# Matte dark museum charcoal cyclorama floor & backdrop
[[accel.shapes]]
type = "obj"
name = "StudioCyclorama"
filename = "meshes/cyclorama.obj"
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.024, 0.026, 0.030]

# Honed dark basalt museum plinths (subtle satin sheen + crisp contact shadows)
[[accel.shapes]]
type = "obj"
name = "BasaltPlinths"
filename = "meshes/gallery_plinth.obj"
  [accel.shapes.bsdf]
  type = "roughplastic"
  distribution = "ggx"
  alpha = 0.14
  int_ior = 1.54
  ext_ior = 1.0
  albedo = [0.028, 0.030, 0.035]

# Brushed gold/brass perimeter trim bands
[[accel.shapes]]
type = "obj"
name = "BrassTrim"
filename = "meshes/brass_trim.obj"
  [accel.shapes.bsdf]
  type = "roughconductor"
  distribution = "ggx"
  alpha = [0.14, 0.14]
  eta = [0.18, 0.42, 1.37]
  kappa = [3.42, 2.35, 1.77]

# Center Hero: Stanford Asian Dragon in Imperial Burmese Emerald Jadeite
[[accel.shapes]]
type = "obj"
name = "ImperialJadeDragon"
filename = "meshes/jade_dragon.obj"
  [accel.shapes.bsdf]
  type = "roughdielectric"
  distribution = "ggx"
  alpha = [0.038, 0.038]
  int_ior = 1.66
  ext_ior = 1.000277
  [accel.shapes.medium]
  type = "homogeneous"
  mu_a = [38.0, 4.8, 25.0]
  mu_s = [42.0, 58.0, 44.0]
    [accel.shapes.medium.phase_function]
    type = "hg"
    g = 0.68

# Left: Stanford Winged Angel (Lucy) in Warm Translucent Honey-Carnelian Amber
[[accel.shapes]]
type = "obj"
name = "HoneyAmberLucy"
filename = "meshes/amber_lucy.obj"
  [accel.shapes.bsdf]
  type = "roughdielectric"
  distribution = "ggx"
  alpha = [0.052, 0.052]
  int_ior = 1.54
  ext_ior = 1.000277
  [accel.shapes.medium]
  type = "homogeneous"
  mu_a = [2.6, 14.5, 44.0]
  mu_s = [48.0, 42.0, 32.0]
    [accel.shapes.medium.phase_function]
    type = "hg"
    g = 0.68

# Right: Stanford Happy Buddha in Blush Rose Quartz / Pink Alabaster
[[accel.shapes]]
type = "obj"
name = "RoseQuartzBuddha"
filename = "meshes/rosequartz_buddha.obj"
  [accel.shapes.bsdf]
  type = "roughdielectric"
  distribution = "ggx"
  alpha = [0.045, 0.045]
  int_ior = 1.55
  ext_ior = 1.000277
  [accel.shapes.medium]
  type = "homogeneous"
  mu_a = [3.4, 21.0, 15.5]
  mu_s = [52.0, 46.0, 48.0]
    [accel.shapes.medium.phase_function]
    type = "hg"
    g = 0.65

# Warm golden rim-backlight strictly above camera frustum (y_top_frame at z=-0.55 is ~1.18m)
[[accel.shapes]]
type = "rectangle"
name = "GoldenRimBacklight"
to_world = [
  {{ type = "scaling", scale = [1.15, 1.0, 0.36] }},
  {{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = 135.0 }},
  {{ type = "translation", translate = [0.0, 1.52, -0.55] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
  radiance = [11.5, 9.2, 6.4]

# Overhead museum softbox for crisp specular highlights and top sculptural relief
[[accel.shapes]]
type = "rectangle"
name = "OverheadMuseumSoftbox"
to_world = [
  {{ type = "scaling", scale = [1.25, 1.0, 0.60] }},
  {{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = 180.0 }},
  {{ type = "translation", translate = [0.0, 1.85, 0.45] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
  radiance = [2.8, 3.0, 3.4]

# Soft front-left key fill softbox
[[accel.shapes]]
type = "rectangle"
name = "FrontKeySoftbox"
to_world = [
  {{ type = "scaling", scale = [0.85, 1.0, 0.70] }},
  {{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = 115.0 }},
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = 32.0 }},
  {{ type = "translation", translate = [-1.55, 1.05, 1.45] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
  radiance = [1.8, 1.9, 2.1]

[[emitter]]
type = "environment"
filename = "../../textures/brown_photostudio_02_2k.hdr"
rescale = 0.18
"""
    tnki_path = os.path.join(SCENE_DIR, "subsurface_jade.tnki")
    with open(tnki_path, "w", encoding="utf-8") as f:
        f.write(tnki)
    print(f"Successfully wrote {tnki_path}!")


if __name__ == "__main__":
    main()
