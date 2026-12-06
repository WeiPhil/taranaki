# Scene Format (`.tnki`)

Taranaki uses a clean, human-readable **TOML** scene format with the `.tnki` extension. Every `.tnki` file deserializes directly into a `SceneConfig` (`core/src/scene.rs`) via `serde`.

---

## 1. Top-Level Structure

A `.tnki` scene file consists of a scene `name` and four top-level tables:

1. **`[sampler]`**: Sample generator configuration (e.g., `independent`).
2. **`[integrator]`**: Light transport algorithm (e.g., `path`, `pathvol`, `pssmlt`).
3. **`[sensor]`**: Camera model (`perspective`, `thinlens`), `[sensor.film]`, and `[sensor.film.filter]`.
4. **`[accel]`**: Spatial acceleration structure (`kdtree`, `bvh`, `plain`), containing `[[accel.shapes]]` array-of-tables and an optional `[accel.envmap]` environment emitter.

### Complete Minimal Example

```toml
name = "Minimal Cornell Sphere"

[sampler]
type = "independent"
seed = 0
samples_per_pixel = 256
samples_per_progression = 32

[integrator]
type = "path"
max_depth = 8
rr_start_depth = 5

[sensor]
type = "perspective"
fov = 38.0
to_world = [
  { type = "lookat", origin = [0.0, 1.0, 4.0], target = [0.0, 0.8, 0.0], up = [0.0, 1.0, 0.0] },
]

[sensor.film]
width = 800
height = 600
output_format = "auto"

[sensor.film.filter]
type = "gaussian"
radius = 2.0
std_dev = 0.5

[accel]
type = "bvh"

# 1. Floor
[[accel.shapes]]
type = "rectangle"
to_world = [{ type = "scaling", scale = [5.0, 1.0, 5.0] }]

[accel.shapes.bsdf]
type = "diffuse"
albedo = [0.75, 0.75, 0.75]

# 2. Glass Sphere
[[accel.shapes]]
type = "sphere"
radius = 0.8
center = [0.0, 0.8, 0.0]

[accel.shapes.bsdf]
type = "dielectric"
int_ior = 1.5046
ext_ior = 1.000277

# 3. Overhead Area Light
[[accel.shapes]]
type = "rectangle"
to_world = [
  { type = "rotation", axis = [1.0, 0.0, 0.0], angle = 180.0 },
  { type = "translation", translate = [0.0, 2.8, 0.0] },
]

[accel.shapes.bsdf]
type = "diffuse"
albedo = [0.0, 0.0, 0.0]

[accel.shapes.emitter]
type = "area"
radiance = [12.0, 12.0, 12.0]
```

---

## 2. Coordinate System & Transform Chains (`to_world`)

Taranaki uses a **right-handed 3D coordinate system** where \\(+Y\\) is typically up.

Any 3D `to_world` parameter is specified as an **ordered array of elementary transforms** applied from **left to right (first to last)**:

\\[\mathbf{p}\_{\text{world}} = \mathbf{T}\_n \cdots \mathbf{T}\_2 \mathbf{T}\_1 \mathbf{p}\_{\text{local}}\\]

### Supported 3D Transform Operations (`Transform3Config`)

| Transform `type` | Parameters | Default | Description |
| :--- | :--- | :--- | :--- |
| `"translation"` | `translate = [x, y, z]` | `[0.0, 0.0, 0.0]` | Translates by vector \\((x, y, z)\\) |
| `"scaling"` | `scale = [sx, sy, sz]` *(or scalar `s`)* | `[1.0, 1.0, 1.0]` | Uniform or non-uniform scaling |
| `"rotation"` | `axis = [ax, ay, az]`, `angle = deg` | `axis = [0,0,1]`, `angle = 0.0` | Right-hand rotation around `axis` by `angle` (in degrees) |
| `"lookat"` | `origin = [...]`, `target = [...]`, `up = [...]` | `origin = [0,5,-5]`, `target = [0,0,0]`, `up = [0,1,0]` | Camera/object look-at frame |
| `"raw"` | `matrix = [[...], [...], [...], [...]]` | \\(4 \times 4\\) Identity | Explicit \\(4 \times 4\\) homogeneous matrix |

### Supported 2D UV Transform Operations (`Transform2Config`)

Used by textures (`transform` on `bitmap` and `checkerboard`) and `uv_transform` on `environment`:

- `{ type = "scaling", scale = [su, sv] }`
- `{ type = "translation", translate = [tu, tv] }`
- `{ type = "rotation", angle = deg }`

---

## 3. Flexible Parameter Shorthands

Taranaki's config parser (`core/src/base/configparsing/variants.rs`) provides ergonomic shorthands so `.tnki` files stay concise:

### Roughness (`alpha`)
Microfacet roughness `alpha` accepts either a scalar (isotropic \\(\alpha\_u = \alpha\_v\\)) or a 2-element array (anisotropic \\([\alpha\_u, \alpha\_v]\\)):
```toml
alpha = 0.05            # Isotropic: equivalent to [0.05, 0.05]
alpha = [0.2, 0.005]    # Anisotropic: alpha_u = 0.2, alpha_v = 0.005
```

### Spectra & Textures (`albedo`, `eta`, `kappa`, `radiance`, `mu_a`, `mu_s`)
Any parameter backed by `texture_or_reflectance_spectrum` or `texture_or_illuminant_spectrum` can be written in **four equivalent ways**:

1. **Scalar float** (repeated across all 3 RGB channels):
   ```toml
   albedo = 0.8
   ```
2. **3-element RGB array** (automatically uplifted via Smits' method in `spectral` mode using `SpectrumType::Reflectance` for BSDFs/media and `SpectrumType::Illuminant` for emitters):
   ```toml
   albedo = [0.85, 0.45, 0.20]
   ```
3. **Measured material name string** (for `eta`, `kappa`, or `material`, looked up from `data/materials/`):
   ```toml
   eta = "Cu"
   kappa = "Cu"
   ```
4. **Full `[...]` Texture sub-table** (`constant`, `checkerboard`, or `bitmap`):
   ```toml
   [accel.shapes.bsdf.albedo]
   type = "checkerboard"
   color0 = [0.2, 0.2, 0.2]
   color1 = [0.9, 0.9, 0.9]
   transform = [{ type = "scaling", scale = [8.0, 8.0] }]
   ```
