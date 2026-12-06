#!/usr/bin/env python3
"""
Download and convert the Khronos PBR Sponza Atrium (KhronosGroup/glTF-Sample-Assets)
into Taranaki (.tnki) format with Disney Principled BSDF materials, normal maps,
and directional Mediterranean sunlight pouring into the Renaissance courtyard.
"""
import json
import struct
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import numpy as np

BASE_URL = "https://raw.githubusercontent.com/KhronosGroup/glTF-Sample-Assets/main/Models/Sponza/glTF"
SCENE_DIR = Path("data/scenes/sponza")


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
    dtype_map = {
        5121: np.uint8,
        5123: np.uint16,
        5125: np.uint32,
        5126: np.float32,
    }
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


def build_sponza():
    SCENE_DIR.mkdir(parents=True, exist_ok=True)
    meshes_dir = SCENE_DIR / "meshes"
    tex_dir = SCENE_DIR / "textures"
    meshes_dir.mkdir(parents=True, exist_ok=True)
    tex_dir.mkdir(parents=True, exist_ok=True)

    gltf_path = SCENE_DIR / "Sponza.gltf"
    bin_path = SCENE_DIR / "Sponza.bin"
    print("Downloading Sponza.gltf and Sponza.bin...")
    download_file(f"{BASE_URL}/Sponza.gltf", gltf_path)
    download_file(f"{BASE_URL}/Sponza.bin", bin_path)

    gltf = json.loads(gltf_path.read_text(encoding="utf-8"))
    bin_bytes = bin_path.read_bytes()

    images = gltf.get("images", [])
    textures = gltf.get("textures", [])
    materials = gltf.get("materials", [])

    # Download all referenced images in parallel
    def dl_img(img):
        uri = img["uri"]
        download_file(f"{BASE_URL}/{uri}", tex_dir / uri)

    print(f"Downloading {len(images)} PBR textures...")
    with ThreadPoolExecutor(max_workers=8) as ex:
        list(ex.map(dl_img, images))

    def tex_uri(tex_info):
        if not tex_info:
            return None
        t_idx = tex_info["index"]
        s_idx = textures[t_idx]["source"]
        return f"textures/{images[s_idx]['uri']}"

    # Node scale in Sponza.gltf is 0.008
    node_scale = np.array(gltf["nodes"][0].get("scale", [0.008, 0.008, 0.008]), dtype=np.float64)

    # Group primitives by material index
    mat_groups = {}
    for prim in gltf["meshes"][0]["primitives"]:
        m_idx = prim.get("material", 0)
        mat = materials[m_idx]
        # Skip alpha-card billboard foliage/chains so there are zero opaque billboard card artifacts
        if mat.get("alphaMode") == "MASK":
            continue
        attrs = prim["attributes"]
        pos = get_accessor_array(gltf, bin_bytes, attrs["POSITION"]).astype(np.float64) * node_scale
        nrm = get_accessor_array(gltf, bin_bytes, attrs["NORMAL"]).astype(np.float64) if "NORMAL" in attrs else None
        uv = get_accessor_array(gltf, bin_bytes, attrs["TEXCOORD_0"]).astype(np.float64) if "TEXCOORD_0" in attrs else None
        if uv is not None:
            uv = uv.copy()
            uv[:, 1] = 1.0 - uv[:, 1]
        idx = get_accessor_array(gltf, bin_bytes, prim["indices"]).reshape((-1, 3))
        mat_groups.setdefault(m_idx, []).append((pos, nrm, uv, idx))

    w_min = np.array([1e9, 1e9, 1e9], dtype=np.float64)
    w_max = np.array([-1e9, -1e9, -1e9], dtype=np.float64)
    shape_blocks = []

    for m_idx, chunks in sorted(mat_groups.items()):
        mat = materials[m_idx]
        obj_name = f"sponza_mat_{m_idx:02d}.obj"
        obj_path = meshes_dir / obj_name

        lines = [f"# Khronos Sponza material {m_idx}\n", f"o sponza_mat_{m_idx:02d}\n"]
        v_off = 1
        for pos, nrm, uv, idx in chunks:
            w_min = np.minimum(w_min, pos.min(axis=0))
            w_max = np.maximum(w_max, pos.max(axis=0))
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
                i0, i1, i2 = int(tri[0]) + v_off, int(tri[1]) + v_off, int(tri[2]) + v_off
                if has_uv and has_n:
                    lines.append(f"f {i0}/{i0}/{i0} {i1}/{i1}/{i1} {i2}/{i2}/{i2}\n")
                elif has_uv:
                    lines.append(f"f {i0}/{i0} {i1}/{i1} {i2}/{i2}\n")
                elif has_n:
                    lines.append(f"f {i0}//{i0} {i1}//{i1} {i2}//{i2}\n")
                else:
                    lines.append(f"f {i0} {i1} {i2}\n")
            v_off += pos.shape[0]

        obj_path.write_text("".join(lines), encoding="utf-8")

        pbr = mat.get("pbrMetallicRoughness", {})
        base_tex = tex_uri(pbr.get("baseColorTexture"))
        mr_tex = tex_uri(pbr.get("metallicRoughnessTexture"))
        norm_tex = tex_uri(mat.get("normalTexture"))
        base_factor = pbr.get("baseColorFactor", [0.8, 0.8, 0.8, 1.0])[:3]
        rough_factor = float(pbr.get("roughnessFactor", 0.7))
        metal_factor = float(pbr.get("metallicFactor", 0.0))

        # Construct Principled BSDF (with normalmap wrapper when normalTexture is present)
        if base_tex:
            bc_str = f'{{ type = "bitmap", filename = "{base_tex}" }}'
        else:
            bc_str = f"[{base_factor[0]:.4f}, {base_factor[1]:.4f}, {base_factor[2]:.4f}]"

        if mr_tex:
            rough_str = f'{{ type = "bitmap", filename = "{mr_tex}", channel = "G" }}'
            metal_str = f'{{ type = "bitmap", filename = "{mr_tex}", channel = "B" }}'
        else:
            rough_str = f"{rough_factor:.4f}"
            metal_str = f"{metal_factor:.4f}"

        principled_str = (
            f'{{ type = "principled", base_color = {bc_str}, '
            f'roughness = {rough_str}, metallic = {metal_str}, specular = 0.5 }}'
        )
        if norm_tex:
            inner_bsdf = f'{{ type = "normalmap", normalmap = {{ filename = "{norm_tex}" }}, bsdf = {principled_str} }}'
        else:
            inner_bsdf = principled_str

        shape_blocks.append(
            f'[[accel.shapes]]\n'
            f'type = "obj"\n'
            f'name = "sponza_mat_{m_idx:02d}"\n'
            f'filename = "meshes/{obj_name}"\n'
            f'bsdf = {{ type = "doublesided", bsdf = {inner_bsdf} }}\n'
        )

    print(f"Exported {len(shape_blocks)} Sponza material groups! World BBox: {w_min.round(3)} .. {w_max.round(3)}")

    # Build sponza.tnki with golden Mediterranean afternoon sun pouring diagonally into the atrium
    # plus warm sky portal above the open courtyard roof!
    tnki_text = f"""# Khronos PBR Sponza Palace Atrium (Marko Dabrovic / Frank Meinl / Crytek / Khronos Group)
name = "The Sponza Palace Atrium (Khronos PBR)"

[sampler]
type = "independent"
samples_per_pixel = 512
samples_per_progression = 16

[integrator]
type = "path"
max_depth = 12
rr_start_depth = 4

[sensor]
type = "perspective"
fov = 58.0
to_world = [
  {{ type = "lookat", origin = [-9.20, 2.05, -0.35], target = [4.50, 3.10, 0.15], up = [0.0, 1.0, 0.0] }}
]

[sensor.film]
width = 1024
height = 576

[sensor.film.filter]
type = "gaussian"

[accel]
type = "bvh"

{chr(10).join(shape_blocks)}
# Golden-hour directional Mediterranean sunlight pouring diagonally through the upper skylight into the colonnade
[[accel.shapes]]
type = "rectangle"
name = "sponza_sun_portal"
to_world = [
  {{ type = "scaling", scale = [6.2, 1.0, 1.7] }},
  {{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = 154.0 }},
  {{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = -15.0 }},
  {{ type = "translation", translate = [0.2, 9.75, -0.45] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "collimated"
  exponent = 16.0
  radiance = [38.0, 26.5, 14.5]

# Soft azure sky portal spanning the open atrium skylight (strictly below y=10.2m roof tiles)
[[accel.shapes]]
type = "rectangle"
name = "sponza_sky_portal"
to_world = [
  {{ type = "scaling", scale = [6.8, 1.0, 1.85] }},
  {{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = 180.0 }},
  {{ type = "translation", translate = [-0.2, 9.95, -0.25] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "area"
  radiance = [3.6, 4.8, 6.8]

# Warm bounce fill from behind the camera along the west colonnade
[[accel.shapes]]
type = "rectangle"
name = "west_arcade_fill"
to_world = [
  {{ type = "scaling", scale = [2.4, 1.0, 2.0] }},
  {{ type = "rotation", axis = [0.0, 0.0, 1.0], angle = -90.0 }},
  {{ type = "translation", translate = [-10.6, 3.0, -0.25] }},
]
  [accel.shapes.bsdf]
  type = "diffuse"
  albedo = [0.0, 0.0, 0.0]
  [accel.shapes.emitter]
  type = "collimated"
  exponent = 3.0
  radiance = [3.4, 2.7, 1.9]
"""
    tnki_path = SCENE_DIR / "sponza.tnki"
    tnki_path.write_text(tnki_text, encoding="utf-8")
    print(f"Successfully wrote {tnki_path}!")


if __name__ == "__main__":
    build_sponza()
