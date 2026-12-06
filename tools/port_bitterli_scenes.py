#!/usr/bin/env python3
"""
Port Benedikt Bitterli's Rendering Resources (Mitsuba v3 XML archives) to Taranaki (.tnki) format.
"""
import argparse
import math
import os
import zipfile
import xml.etree.ElementTree as ET
import numpy as np

DEFAULT_SCENES = [
    # 100% natively supported scenes
    "coffee",
    "spaceship",
    "veach-ajar",
    "veach-bidir",
    "glass-of-water",
    "staircase",
    "staircase2",
    "classroom",
    "dining-room",
    "bathroom2",
    "lamp",
    "living-room-3",
    "car",
    "car2",
    # Indoor scenes with a single masked material (unwrapped to inner BSDF)
    "bedroom",
    "kitchen",
    "living-room",
    "living-room-2",
    "bathroom",
]


def find_first(el, *tags):
    for t in tags:
        found = el.find(t)
        if found is not None:
            return found
    return None


def write_rgbe_hdr(img, hdr_path):
    h, w, _ = img.shape
    img = np.maximum(img, 0.0)
    max_c = np.max(img, axis=2)
    mantissa, exp = np.frexp(max_c)
    scale_factor = np.where(max_c > 1e-32, mantissa * 256.0 / np.maximum(max_c, 1e-32), 0.0)
    rgbe = np.zeros((h, w, 4), dtype=np.uint8)
    mask = max_c > 1e-32
    rgbe[:, :, 0] = np.where(mask, np.clip(img[:, :, 0] * scale_factor, 0, 255), 0).astype(np.uint8)
    rgbe[:, :, 1] = np.where(mask, np.clip(img[:, :, 1] * scale_factor, 0, 255), 0).astype(np.uint8)
    rgbe[:, :, 2] = np.where(mask, np.clip(img[:, :, 2] * scale_factor, 0, 255), 0).astype(np.uint8)
    rgbe[:, :, 3] = np.where(mask, np.clip(exp + 128, 0, 255), 0).astype(np.uint8)
    with open(hdr_path, "wb") as f:
        f.write(b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n")
        f.write(f"-Y {h} +X {w}\n".encode("ascii"))
        f.write(rgbe.tobytes())


def pfm_to_hdr(pfm_bytes, hdr_path):
    idx = 0
    lines = []
    while len(lines) < 3:
        nl = pfm_bytes.index(b"\n", idx)
        line = pfm_bytes[idx:nl].decode("ascii").strip()
        if not line.startswith("#") and line:
            lines.append(line)
        idx = nl + 1
    w, h = map(int, lines[1].split())
    scale = float(lines[2])
    endian = "<" if scale < 0 else ">"
    data = np.frombuffer(pfm_bytes, dtype=endian + "f4", offset=idx)
    img = data.reshape((h, w, 3))[::-1, :, :]
    write_rgbe_hdr(img, hdr_path)


def write_unit_disk_obj(obj_path, segments=32):
    os.makedirs(os.path.dirname(obj_path), exist_ok=True)
    with open(obj_path, "w", encoding="utf-8") as f:
        f.write("# Unit disk in XY plane with +Z normal\n")
        f.write("v 0.0 0.0 0.0\n")
        f.write("vn 0.0 0.0 1.0\n")
        f.write("vt 0.5 0.5\n")
        for i in range(segments):
            angle = 2.0 * math.pi * i / segments
            x = math.cos(angle)
            y = math.sin(angle)
            u = 0.5 + 0.5 * x
            v = 0.5 + 0.5 * y
            f.write(f"v {x:.6f} {y:.6f} 0.0\n")
            f.write("vn 0.0 0.0 1.0\n")
            f.write(f"vt {u:.6f} {v:.6f}\n")
        for i in range(segments):
            i0 = 2 + i
            i1 = 2 + ((i + 1) % segments)
            f.write(f"f {1}/{1}/{1} {i0}/{i0}/{i0} {i1}/{i1}/{i1}\n")


def parse_rgb(val_str):
    parts = [float(x.strip()) for x in val_str.replace(",", " ").split() if x.strip()]
    if len(parts) == 1:
        parts = [parts[0], parts[0], parts[0]]
    return f"[{parts[0]:.6g}, {parts[1]:.6g}, {parts[2]:.6g}]", parts


def format_matrix_col_major(val_str):
    m = [float(x) for x in val_str.split()]
    c0 = f"[{m[0]:.6g}, {m[4]:.6g}, {m[8]:.6g}, {m[12]:.6g}]"
    c1 = f"[{m[1]:.6g}, {m[5]:.6g}, {m[9]:.6g}, {m[13]:.6g}]"
    c2 = f"[{m[2]:.6g}, {m[6]:.6g}, {m[10]:.6g}, {m[14]:.6g}]"
    c3 = f"[{m[3]:.6g}, {m[7]:.6g}, {m[11]:.6g}, {m[15]:.6g}]"
    return f"[{c0}, {c1}, {c2}, {c3}]", m


def is_identity_matrix(m):
    ident = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]
    return all(abs(a - b) < 1e-6 for a, b in zip(m, ident))


def parse_transform3(tr_el, is_rectangle=False):
    items = []
    if is_rectangle:
        items.append('{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = 90.0 }')
    if tr_el is not None:
        for child in tr_el:
            if child.tag == "matrix":
                col_str, m = format_matrix_col_major(child.attrib["value"])
                if not is_identity_matrix(m):
                    items.append(f'{{ type = "raw", matrix = {col_str} }}')
            elif child.tag == "scale":
                if "value" in child.attrib:
                    v = float(child.attrib["value"])
                    items.append(f'{{ type = "scaling", scale = [{v:.6g}, {v:.6g}, {v:.6g}] }}')
                else:
                    sx = float(child.attrib.get("x", 1.0))
                    sy = float(child.attrib.get("y", 1.0))
                    sz = float(child.attrib.get("z", 1.0))
                    items.append(f'{{ type = "scaling", scale = [{sx:.6g}, {sy:.6g}, {sz:.6g}] }}')
            elif child.tag == "translate":
                if "value" in child.attrib:
                    _, pts = parse_rgb(child.attrib["value"])
                    items.append(f'{{ type = "translation", translate = [{pts[0]:.6g}, {pts[1]:.6g}, {pts[2]:.6g}] }}')
                else:
                    tx = float(child.attrib.get("x", 0.0))
                    ty = float(child.attrib.get("y", 0.0))
                    tz = float(child.attrib.get("z", 0.0))
                    items.append(f'{{ type = "translation", translate = [{tx:.6g}, {ty:.6g}, {tz:.6g}] }}')
            elif child.tag == "rotate":
                rx = float(child.attrib.get("x", 0.0))
                ry = float(child.attrib.get("y", 0.0))
                rz = float(child.attrib.get("z", 0.0))
                ang = float(child.attrib.get("angle", 0.0))
                items.append(f'{{ type = "rotation", axis = [{rx:.6g}, {ry:.6g}, {rz:.6g}], angle = {ang:.6g} }}')
    return items


def parse_texture(tex_el):
    ttype = tex_el.attrib.get("type")
    if ttype == "bitmap":
        fn = ""
        for s in tex_el.findall("string"):
            if s.attrib.get("name") == "filename":
                fn = s.attrib["value"]
        tr_el = tex_el.find("transform")
        tr_items = []
        if tr_el is not None:
            for c in tr_el:
                if c.tag == "scale":
                    sx = float(c.attrib.get("x", c.attrib.get("value", 1.0)))
                    sy = float(c.attrib.get("y", c.attrib.get("value", 1.0)))
                    tr_items.append(f'{{ type = "scaling", scale = [{sx:.6g}, {sy:.6g}] }}')
        if tr_items:
            return f'{{ type = "bitmap", filename = "{fn}", transform = [{", ".join(tr_items)}] }}'
        return f'{{ type = "bitmap", filename = "{fn}" }}'
    elif ttype == "checkerboard":
        c0 = "[0.8, 0.8, 0.8]"
        c1 = "[0.2, 0.2, 0.2]"
        for r in tex_el.findall("rgb"):
            if r.attrib.get("name") == "color0":
                c0, _ = parse_rgb(r.attrib["value"])
            elif r.attrib.get("name") == "color1":
                c1, _ = parse_rgb(r.attrib["value"])
        tr_el = tex_el.find("transform")
        tr_items = []
        if tr_el is not None:
            for c in tr_el:
                if c.tag == "scale":
                    sx = float(c.attrib.get("x", c.attrib.get("value", 1.0)))
                    sy = float(c.attrib.get("y", c.attrib.get("value", 1.0)))
                    tr_items.append(f'{{ type = "scaling", scale = [{sx:.6g}, {sy:.6g}] }}')
        if tr_items:
            return f'{{ type = "checkerboard", color0 = {c0}, color1 = {c1}, transform = [{", ".join(tr_items)}] }}'
        return f'{{ type = "checkerboard", color0 = {c0}, color1 = {c1} }}'
    return "[0.5, 0.5, 0.5]"


def parse_bsdf(bsdf_el, bsdf_defs, scene_name=""):
    if bsdf_el is None:
        return '{ type = "diffuse" }'
    if bsdf_el.tag == "ref":
        return bsdf_defs.get(bsdf_el.attrib["id"], '{ type = "diffuse" }')
    btype = bsdf_el.attrib.get("type", "diffuse")
    if btype == "twosided":
        inner = find_first(bsdf_el, "bsdf", "ref")
        inner_str = parse_bsdf(inner, bsdf_defs, scene_name)
        if '"dielectric"' in inner_str or '"roughdielectric"' in inner_str:
            return inner_str
        return f'{{ type = "doublesided", bsdf = {inner_str} }}'
    elif btype == "mask":
        inner = find_first(bsdf_el, "bsdf", "ref")
        return parse_bsdf(inner, bsdf_defs, scene_name)
    elif btype == "bumpmap":
        tex_el = bsdf_el.find("texture")
        fn = ""
        if tex_el is not None:
            for s in tex_el.findall("string"):
                if s.attrib.get("name") == "filename":
                    fn = s.attrib["value"]
        inner = find_first(bsdf_el, "bsdf", "ref")
        inner_str = parse_bsdf(inner, bsdf_defs, scene_name)
        return f'{{ type = "bumpmap", bitmap = {{ filename = "{fn}" }}, bsdf = {inner_str} }}'
    elif btype == "diffuse":
        albedo = "[0.5, 0.5, 0.5]"
        for c in bsdf_el:
            if c.tag in ("rgb", "float") and c.attrib.get("name") == "reflectance":
                albedo, _ = parse_rgb(c.attrib["value"])
            elif c.tag == "texture" and c.attrib.get("name") == "reflectance":
                albedo = parse_texture(c)
        return f'{{ type = "diffuse", albedo = {albedo} }}'
    elif btype in ("plastic", "roughplastic"):
        min_p_alpha = 0.22 if scene_name == "classroom" else 0.04
        alpha = f"{min_p_alpha:.6g}" if btype == "plastic" else f"{max(0.1, min_p_alpha):.6g}"
        dist = "beckmann" if btype == "plastic" else "ggx"
        int_ior = "1.5"
        ext_ior = "1.0"
        albedo = "[0.5, 0.5, 0.5]"
        for c in bsdf_el:
            nm = c.attrib.get("name", "")
            if c.tag == "float" and nm == "alpha":
                alpha = f"{max(float(c.attrib['value']), min_p_alpha):.6g}"
            elif c.tag == "float" and nm == "int_ior":
                int_ior = f"{float(c.attrib['value']):.6g}"
            elif c.tag == "float" and nm == "ext_ior":
                ext_ior = f"{float(c.attrib['value']):.6g}"
            elif c.tag == "string" and nm == "distribution":
                dist = c.attrib["value"].lower()
                if dist not in ("ggx", "beckmann"):
                    dist = "ggx"
            elif c.tag in ("rgb", "float") and nm == "diffuse_reflectance":
                albedo, _ = parse_rgb(c.attrib["value"])
            elif c.tag == "texture" and nm == "diffuse_reflectance":
                albedo = parse_texture(c)
        return f'{{ type = "roughplastic", alpha = {alpha}, distribution = "{dist}", int_ior = {int_ior}, ext_ior = {ext_ior}, albedo = {albedo} }}'
    elif btype in ("conductor", "roughconductor"):
        # Regularize pure mirror conductors on classroom desk legs to prevent sun-caustic fireflies
        btype_out = "roughconductor" if (btype == "conductor" and scene_name == "classroom") else btype
        min_c_alpha = 0.25 if scene_name == "classroom" else 0.005
        alpha = f"{max(0.08, min_c_alpha):.6g}" if btype == "conductor" else f"{max(0.1, min_c_alpha):.6g}"
        alpha_u = None
        alpha_v = None
        dist = "ggx"
        eta = None
        k = None
        spec = None
        for c in bsdf_el:
            nm = c.attrib.get("name", "")
            if c.tag == "float" and nm == "alpha":
                alpha = f"{max(float(c.attrib['value']), min_c_alpha):.6g}"
            elif c.tag == "float" and nm == "alpha_u":
                alpha_u = max(float(c.attrib["value"]), min_c_alpha)
            elif c.tag == "float" and nm == "alpha_v":
                alpha_v = max(float(c.attrib["value"]), min_c_alpha)
            elif c.tag == "string" and nm == "distribution":
                dist = c.attrib["value"].lower()
                if dist not in ("ggx", "beckmann"):
                    dist = "ggx"
            elif c.tag in ("rgb", "float") and nm == "eta":
                eta, _ = parse_rgb(c.attrib["value"])
            elif c.tag in ("rgb", "float") and nm == "k":
                k, _ = parse_rgb(c.attrib["value"])
            elif c.tag in ("rgb", "float") and nm == "specular_reflectance":
                spec, _ = parse_rgb(c.attrib["value"])
            elif c.tag == "texture" and nm == "specular_reflectance":
                spec = parse_texture(c)
        fields = [f'type = "{btype_out}"']
        if btype_out == "roughconductor":
            if alpha_u is not None and alpha_v is not None:
                fields.append(f"alpha = [{alpha_u:.6g}, {alpha_v:.6g}]")
            else:
                fields.append(f"alpha = {alpha}")
            fields.append(f'distribution = "{dist}"')
        if eta is not None:
            fields.append(f"eta = {eta}")
        if k is not None:
            fields.append(f"kappa = {k}")
        if spec is not None and spec != "[1, 1, 1]":
            fields.append(f"specular_reflectance = {spec}")
        return "{ " + ", ".join(fields) + " }"
    elif btype in ("dielectric", "thindielectric"):
        int_ior = "1.5"
        ext_ior = "1.0"
        for c in bsdf_el:
            nm = c.attrib.get("name", "")
            if c.tag == "float" and nm == "int_ior":
                int_ior = f"{float(c.attrib['value']):.6g}"
            elif c.tag == "float" and nm == "ext_ior":
                ext_ior = f"{float(c.attrib['value']):.6g}"
        return f'{{ type = "dielectric", int_ior = {int_ior}, ext_ior = {ext_ior} }}'
    elif btype == "roughdielectric":
        alpha = "0.1"
        dist = "ggx"
        int_ior = "1.5"
        ext_ior = "1.0"
        for c in bsdf_el:
            nm = c.attrib.get("name", "")
            if c.tag == "float" and nm == "alpha":
                alpha = f"{max(float(c.attrib['value']), 0.0001):.6g}"
            elif c.tag == "float" and nm == "int_ior":
                int_ior = f"{float(c.attrib['value']):.6g}"
            elif c.tag == "float" and nm == "ext_ior":
                ext_ior = f"{float(c.attrib['value']):.6g}"
            elif c.tag == "string" and nm == "distribution":
                dist = c.attrib["value"].lower()
                if dist not in ("ggx", "beckmann"):
                    dist = "ggx"
        return f'{{ type = "roughdielectric", alpha = {alpha}, distribution = "{dist}", int_ior = {int_ior}, ext_ior = {ext_ior} }}'
    return '{ type = "diffuse" }'


def convert_scene(scene_name, src_dir, dst_root, spp_override=512):
    zip_path = os.path.join(src_dir, scene_name + ".zip")
    out_dir = os.path.join(dst_root, scene_name)
    os.makedirs(out_dir, exist_ok=True)

    extracted_xml = os.path.join(src_dir, scene_name, "scene_v3.xml")
    if os.path.exists(zip_path):
        with zipfile.ZipFile(zip_path, "r") as zf:
            for member in zf.namelist():
                parts = member.split("/", 1)
                if len(parts) < 2 or not parts[1]:
                    continue
                rel = parts[1]
                if rel.startswith(("models/", "textures/")) and not rel.endswith("/"):
                    target_path = os.path.join(out_dir, rel.replace("/", os.sep))
                    os.makedirs(os.path.dirname(target_path), exist_ok=True)
                    if rel.endswith(".pfm"):
                        hdr_path = target_path[:-4] + ".hdr"
                        if not os.path.exists(hdr_path):
                            pfm_to_hdr(zf.read(member), hdr_path)
                    else:
                        if not os.path.exists(target_path):
                            with open(target_path, "wb") as f:
                                f.write(zf.read(member))

            xml_file = [f for f in zf.namelist() if f.endswith("scene_v3.xml")][0]
            xml_text = zf.read(xml_file).decode("utf-8")
    else:
        with open(extracted_xml, "r", encoding="utf-8") as f:
            xml_text = f.read()

    root = ET.fromstring(xml_text)
    defaults = {}
    for d in root.findall("default"):
        defaults["$" + d.attrib["name"]] = d.attrib["value"]

    for el in root.iter():
        for k, v in list(el.attrib.items()):
            if v in defaults:
                el.attrib[k] = defaults[v]

    has_medium = any(sh.find("medium") is not None for sh in root.findall("shape"))
    integ_el = root.find("integrator")
    integ_type = integ_el.attrib.get("type", "path") if integ_el is not None else "path"
    if integ_type == "volpath":
        integ_type = "pathvol" if has_medium else "path"
    elif integ_type not in ("path", "pathvol"):
        integ_type = "path"
    max_depth = 10
    if integ_el is not None:
        for i in integ_el.findall("integer"):
            if i.attrib.get("name") == "max_depth":
                max_depth = min(int(i.attrib["value"]), 10)

    sensor_el = root.find("sensor")
    fov = 35.0
    width, height = 1024, 576
    default_scene_spp = {"kitchen": 1536, "classroom": 1024}.get(scene_name, 512)
    spp = spp_override if spp_override is not None else default_scene_spp
    origin = [0, 0, 5]
    target = [0, 0, 0]
    up = [0, 1, 0]
    if sensor_el is not None:
        for fl in sensor_el.findall("float"):
            if fl.attrib.get("name") == "fov":
                fov = float(fl.attrib["value"])
        tr_el = sensor_el.find("transform")
        if tr_el is not None:
            mat_el = tr_el.find("matrix")
            if mat_el is not None:
                _, m = format_matrix_col_major(mat_el.attrib["value"])
                origin = [m[3], m[7], m[11]]
                target = [m[3] + m[2], m[7] + m[6], m[11] + m[10]]
                up = [m[1], m[5], m[9]]
        film_el = sensor_el.find("film")
        if film_el is not None:
            for i in film_el.findall("integer"):
                if i.attrib.get("name") == "width":
                    width = int(i.attrib["value"])
                elif i.attrib.get("name") == "height":
                    height = int(i.attrib["value"])
        # Normalize resolution to match gallery aspect & fast render times
        if width == 1280 and height == 720:
            width, height = 1024, 576
        elif width == 720 and height == 1280:
            width, height = 576, 1024
        elif width == 1024 and height == 1024:
            width, height = 768, 768

    bsdf_defs = {}
    for el in root:
        if el.tag == "bsdf" and "id" in el.attrib:
            bsdf_defs[el.attrib["id"]] = parse_bsdf(el, bsdf_defs, scene_name)
            for sub in el.findall("bsdf"):
                if "id" in sub.attrib:
                    bsdf_defs[sub.attrib["id"]] = bsdf_defs[el.attrib["id"]]

    lines = []
    title = scene_name.replace("-", " ").title()
    lines.append(f"# Ported from Benedikt Bitterli's Rendering Resources ({scene_name})")
    lines.append(f'name = "Bitterli - {title}"')
    lines.append("")
    lines.append("[sampler]")
    lines.append('type = "independent"')
    lines.append(f"samples_per_pixel = {spp}")
    lines.append("samples_per_progression = 16")
    lines.append("")
    lines.append("[integrator]")
    lines.append(f'type = "{integ_type}"')
    lines.append(f"max_depth = {max_depth}")
    lines.append("rr_start_depth = 4")
    lines.append("")
    lines.append("[sensor]")
    lines.append('type = "perspective"')
    lines.append(f"fov = {fov:.6g}")
    lines.append("to_world = [")
    lines.append(
        f'  {{ type = "lookat", origin = [{origin[0]:.6g}, {origin[1]:.6g}, {origin[2]:.6g}], target = [{target[0]:.6g}, {target[1]:.6g}, {target[2]:.6g}], up = [{up[0]:.6g}, {up[1]:.6g}, {up[2]:.6g}] }}'
    )
    lines.append("]")
    lines.append("")
    lines.append("[sensor.film]")
    lines.append(f"width = {width}")
    lines.append(f"height = {height}")
    lines.append("")
    lines.append("[sensor.film.filter]")
    lines.append('type = "gaussian"')
    lines.append("")
    lines.append("[accel]")
    lines.append('type = "bvh"')
    lines.append("")

    need_disk = False
    for sh in root.findall("shape"):
        stype = sh.attrib.get("type")
        sid = sh.attrib.get("id", stype)
        bsdf_child = find_first(sh, "bsdf", "ref")
        bsdf_str = parse_bsdf(bsdf_child, bsdf_defs, scene_name)

        em_el = sh.find("emitter")
        em_str = None
        if em_el is not None and em_el.attrib.get("type") == "area":
            # In kitchen, skip the 3 tiny 2.9cm under-cabinet rectangle strips so 100% of NEE samples
            # go to the primary 3.57 m^2 sunlit window emitter!
            if scene_name == "kitchen" and stype == "rectangle":
                tr_m = sh.find("transform/matrix")
                if tr_m is not None:
                    _, m_vals = format_matrix_col_major(tr_m.attrib["value"])
                    if abs(m_vals[0]) < 0.05:
                        continue
            rad = "[1.0, 1.0, 1.0]"
            for c in em_el:
                if c.tag in ("rgb", "float") and c.attrib.get("name") == "radiance":
                    rad, _ = parse_rgb(c.attrib["value"])
            em_str = f'{{ type = "area", radiance = {rad} }}'

        med_el = sh.find("medium")
        med_str = None
        if med_el is not None and med_el.attrib.get("type") == "homogeneous":
            alb = [0.0, 0.0, 0.0]
            sigt = [1.0, 1.0, 1.0]
            scale = 1.0
            for c in med_el:
                if c.tag in ("rgb", "float") and c.attrib.get("name") == "albedo":
                    _, alb = parse_rgb(c.attrib["value"])
                elif c.tag in ("rgb", "float") and c.attrib.get("name") == "sigma_t":
                    _, sigt = parse_rgb(c.attrib["value"])
                elif c.tag == "float" and c.attrib.get("name") == "scale":
                    scale = float(c.attrib["value"])
            mu_s = [alb[i] * sigt[i] * scale for i in range(3)]
            mu_a = [(1.0 - alb[i]) * sigt[i] * scale for i in range(3)]
            med_str = f'{{ type = "homogeneous", mu_a = [{mu_a[0]:.6g}, {mu_a[1]:.6g}, {mu_a[2]:.6g}], mu_s = [{mu_s[0]:.6g}, {mu_s[1]:.6g}, {mu_s[2]:.6g}] }}'

        lines.append("[[accel.shapes]]")
        if stype == "obj":
            fn = ""
            face_normals = False
            for c in sh:
                if c.tag == "string" and c.attrib.get("name") == "filename":
                    fn = c.attrib["value"]
                elif c.tag == "boolean" and c.attrib.get("name") == "face_normals":
                    face_normals = c.attrib["value"].lower() == "true"
            lines.append('type = "obj"')
            lines.append(f'name = "{sid}"')
            lines.append(f'filename = "{fn}"')
            if face_normals:
                lines.append("geometric_normals = true")
            tr_items = parse_transform3(sh.find("transform"), is_rectangle=False)
            if tr_items:
                lines.append(f"to_world = [{', '.join(tr_items)}]")
        elif stype == "disk":
            need_disk = True
            lines.append('type = "obj"')
            lines.append(f'name = "{sid}"')
            lines.append('filename = "models/unit_disk.obj"')
            tr_items = parse_transform3(sh.find("transform"), is_rectangle=False)
            if tr_items:
                lines.append(f"to_world = [{', '.join(tr_items)}]")
        elif stype == "rectangle":
            lines.append('type = "rectangle"')
            lines.append(f'name = "{sid}"')
            tr_items = parse_transform3(sh.find("transform"), is_rectangle=True)
            if tr_items:
                lines.append(f"to_world = [{', '.join(tr_items)}]")
        elif stype == "sphere":
            lines.append('type = "sphere"')
            lines.append(f'name = "{sid}"')
            for c in sh:
                if c.tag == "float" and c.attrib.get("name") == "radius":
                    lines.append(f"radius = {float(c.attrib['value']):.6g}")
                elif c.tag == "point" and c.attrib.get("name") == "center":
                    cx = float(c.attrib.get("x", 0.0))
                    cy = float(c.attrib.get("y", 0.0))
                    cz = float(c.attrib.get("z", 0.0))
                    lines.append(f"center = [{cx:.6g}, {cy:.6g}, {cz:.6g}]")
            tr_items = parse_transform3(sh.find("transform"), is_rectangle=False)
            if tr_items:
                lines.append(f"to_world = [{', '.join(tr_items)}]")

        lines.append(f"bsdf = {bsdf_str}")
        if scene_name == "living-room-2" and sid == "TvScreen":
            lines[-1] = 'bsdf = { type = "doublesided", bsdf = { type = "roughplastic", alpha = 0.015, distribution = "ggx", int_ior = 1.5, ext_ior = 1, albedo = [0.012, 0.012, 0.015] } }'
        if em_str:
            lines.append(f"emitter = {em_str}")
        if med_str and stype in ("obj", "sphere", "cube", "disk"):
            lines.append(f"medium = {med_str}")
        lines.append("")

    if need_disk:
        write_unit_disk_obj(os.path.join(out_dir, "models", "unit_disk.obj"))

    if scene_name == "classroom":
        # 1. Warm golden afternoon collimated sun portal outside the left window bank
        #    Positioned ~85 deg off-axis from the camera (100% invisible through the windows) so
        #    low golden-hour sunbeams rake across the student desks, wooden lectern, and chalkboard.
        d_vec = np.array([0.68, -0.20, -0.70], dtype=np.float64)
        d_vec /= np.linalg.norm(d_vec)
        # Rotation taking local +Y ([0, 1, 0]) to d_vec
        up_vec = np.array([0.0, 1.0, 0.0], dtype=np.float64)
        rot_axis = np.cross(up_vec, d_vec)
        rot_axis /= np.linalg.norm(rot_axis)
        rot_ang = math.degrees(math.acos(float(np.clip(np.dot(up_vec, d_vec), -1.0, 1.0))))
        lines.append("[[accel.shapes]]")
        lines.append('type = "rectangle"')
        lines.append('name = "ClassroomAfternoonSunPortal"')
        lines.append(
            "to_world = ["
            '{ type = "scaling", scale = [1.0, 1.0, 2.0] }, '
            f'{{ type = "rotation", axis = [{rot_axis[0]:.6g}, {rot_axis[1]:.6g}, {rot_axis[2]:.6g}], angle = {rot_ang:.6g} }}, '
            '{ type = "translation", translate = [-11.5, 4.35, 5.5] }'
            "]"
        )
        lines.append('bsdf = { type = "diffuse", albedo = [0.0, 0.0, 0.0] }')
        lines.append('emitter = { type = "collimated", exponent = 48.0, radiance = [520.0, 355.0, 180.0] }')
        lines.append("")

        # 2. Behind-camera indoor bounce portal (strictly behind camera z=5.88653, in front of back wall z=5.982)
        #    to provide smooth 1-bounce NEE fill to the classroom ceiling and walls.
        lines.append("[[accel.shapes]]")
        lines.append('type = "rectangle"')
        lines.append('name = "ClassroomRearBouncePortal"')
        lines.append(
            'to_world = ['
            '{ type = "scaling", scale = [3.2, 1.0, 1.05] }, '
            '{ type = "rotation", axis = [1.0, 0.0, 0.0], angle = -90.0 }, '
            '{ type = "translation", translate = [-0.2, 1.75, 5.93] }'
            ']'
        )
        lines.append('bsdf = { type = "diffuse", albedo = [0.0, 0.0, 0.0] }')
        lines.append('emitter = { type = "area", radiance = [1.45, 1.40, 1.32] }')
        lines.append("")

    for em in root.findall("emitter"):
        etype = em.attrib.get("type")
        if etype == "envmap":
            fn = ""
            scale = 1.0
            for c in em:
                if c.tag == "string" and c.attrib.get("name") == "filename":
                    fn = c.attrib["value"]
                    if fn.endswith(".pfm"):
                        fn = fn[:-4] + ".hdr"
                elif c.tag == "float" and c.attrib.get("name") == "scale":
                    scale = float(c.attrib["value"])
            if scene_name == "classroom" and fn.endswith(".exr"):
                os.environ["OPENCV_IO_ENABLE_OPENEXR"] = "1"
                import cv2
                exr_abs = os.path.join(out_dir, fn)
                hdr_rel = fn[:-4] + "_clean.hdr"
                hdr_abs = os.path.join(out_dir, hdr_rel)
                bgr = cv2.imread(exr_abs, cv2.IMREAD_UNCHANGED)
                if bgr is not None:
                    rgb = np.maximum(bgr[:, :, 2::-1].astype(np.float32), 0.0)
                    # Clamp the 174,122-radiance single-pixel solar spike so the outdoor hills & blue sky
                    # remain crisp and firefly-free while ClassroomAfternoonSunPortal provides clean sunbeams.
                    clean_rgb = np.minimum(rgb, 10.0)
                    write_rgbe_hdr(clean_rgb, hdr_abs)
                    fn = hdr_rel
            tr_items = parse_transform3(em.find("transform"), is_rectangle=False)
            lines.append("[[emitter]]")
            lines.append('type = "environment"')
            lines.append(f'filename = "{fn}"')
            if scale != 1.0:
                lines.append(f"rescale = {scale:.6g}")
            if tr_items:
                lines.append(f"to_world = [{', '.join(tr_items)}]")
            lines.append("")
        elif etype == "constant":
            scale = 1.0
            for c in em:
                if c.tag in ("rgb", "float") and c.attrib.get("name") == "radiance":
                    _, pts = parse_rgb(c.attrib["value"])
                    scale = sum(pts) / 3.0
            lines.append("[[emitter]]")
            lines.append('type = "environment"')
            lines.append(f"rescale = {scale:.6g}")
            lines.append("")

    tnki_path = os.path.join(out_dir, f"{scene_name}.tnki")
    with open(tnki_path, "w", encoding="utf-8") as f:
        f.write("\n".join(lines))
    print(f"Ported {scene_name} -> {tnki_path}")


if __name__ == "__main__":
    repo_root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    parser = argparse.ArgumentParser(
        description="Port Benedikt Bitterli's Mitsuba v3 scenes (https://benedikt-bitterli.me/resources/) to Taranaki .tnki"
    )
    parser.add_argument(
        "--src",
        default=os.path.join(repo_root, "data", "scenes", "bitterli"),
        help="Directory containing Bitterli scene folders or scene_v3.zip archives (default: data/scenes/bitterli)",
    )
    parser.add_argument(
        "--dst",
        default=os.path.join(repo_root, "data", "scenes", "bitterli"),
        help="Output directory for ported Taranaki scenes (default: data/scenes/bitterli)",
    )
    parser.add_argument("--spp", type=int, default=None, help="Override samples_per_pixel")
    parser.add_argument("scenes", nargs="*", default=DEFAULT_SCENES)
    args = parser.parse_args()
    for s in args.scenes:
        convert_scene(s, args.src, args.dst, spp_override=args.spp)
