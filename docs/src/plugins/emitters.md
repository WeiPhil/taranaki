# Emitters (`[...emitter]` & `[accel.envmap]`)

Emitters define light sources in the scene. Area and collimated emitters are attached directly to a geometric shape (`[accel.shapes.emitter]`), while environment maps are configured on `[accel.envmap]` (or as standalone emitters in the scene light hierarchy).

### Overview of Available Emitter Plugins

| Plugin `type` | Class | Attachment | Description |
| :--- | :--- | :--- | :--- |
| [`area`](#area) | `AreaEmitter` | Shape (`[accel.shapes.emitter]`) | Diffuse cosine-weighted area light source |
| [`collimated`](#collimated) | `CollimatedEmitter` | Shape (`[accel.shapes.emitter]`) | Directional \\(\cos^k\theta\\) collimated beam / slit emitter |
| [`environment`](#environment) | `EnvironmentEmitter` | Scene (`[accel.envmap]`) | HDR latitude-longitude environment map with 2D hierarchical mipmap warping |
| [`point`](#point) | `PointEmitter` | Standalone | Omnidirectional Dirac point light source |
| [`directional`](#directional) | `DirectionalEmitter` | Standalone | Distant parallel directional light source |
| [`constant`](#constant) | `ConstantEmitter` | Scene | Uniform \\(4\pi\\) constant background environment light |

---

## Area Emitter (`area`) <span class="plugin-badge">type = "area"</span> {#area}

Turns any shape (`rectangle`, `sphere`, `obj`, `cube`) into a diffuse Lambertian area light source that emits radiance uniformly across its front hemisphere (\\(\mathbf{n} \cdot \omega > 0\\)).

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `radiance` | `Texture` / `Spectrum` / `Float` | `[1.0, 1.0, 1.0]` | Emitted spectral radiance \\(L\_e\\) (automatically uplifted as `SpectrumType::Illuminant` in spectral mode) |

### `.tnki` Example

```toml
[[accel.shapes]]
type = "rectangle"
to_world = [
  { type = "rotation", axis = [1.0, 0.0, 0.0], angle = 180.0 },
  { type = "translation", translate = [0.0, 2.5, 0.0] },
]

[accel.shapes.bsdf]
type = "diffuse"
albedo = [0.0, 0.0, 0.0]

[accel.shapes.emitter]
type = "area"
radiance = [15.0, 15.0, 15.0]
```

---

## Collimated Beam Emitter (`collimated`) <span class="plugin-badge">type = "collimated"</span> {#collimated}

Emits directional radiance focused along the surface normal \\(\mathbf{n}\\) according to a cosine-power lobe:

\\[L\_e(\mathbf{p}, \omega) = L\_0 \\, (\max(0, \mathbf{n} \cdot \omega))^{\text{exponent}}\\]

Higher values of `exponent` produce tightly collimated optical beams and slits (ideal for optical prism dispersion and caustic experiments).

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `exponent` | `Float` | `2.0` | Cosine-power collimation exponent \\(k \ge 0\\) |
| `radiance` | `Texture` / `Spectrum` / `Float` | `[1.0, 1.0, 1.0]` | Peak emitted radiance \\(L\_0\\) along the surface normal |

### `.tnki` Example

```toml
[accel.shapes.emitter]
type = "collimated"
exponent = 16.0
radiance = [13.5, 13.5, 13.5]
```

---

## HDR Environment Map Emitter (`environment`) <span class="plugin-badge">type = "environment"</span> {#environment}

Illuminates the scene with a distant latitude-longitude High Dynamic Range (`.hdr` or `.exr`) image-based light (IBL).

For low-variance Next Event Estimation and MIS, `EnvironmentEmitter` precomputes a **luminance-weighted (\\(\sin\theta\\)-corrected) 2D hierarchical mipmap (`HierarchicalMipmap`)** and importance-samples incoming light directions via hierarchical warp inversion.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `filename` | `PathBuf` | `""` | Path to `.hdr` / `.exr` environment map file |
| `rescale` | `Float` | `1.0` | Scalar multiplier applied to environment radiance |
| `format` | `DataFormat` | `"illuminant_rgb"` | Input pixel interpretation |
| `to_world` | `Transform3Config` | Identity | 3D rotation/orientation of the environment sphere |
| `uv_transform` | `Transform2Config` | Identity | 2D UV transform on the equirectangular map |

### `.tnki` Example

```toml
[accel.envmap]
type = "environment"
filename = "../textures/kitchen.hdr"
rescale = 1.0
to_world = [{ type = "rotation", axis = [0.0, 1.0, 0.0], angle = 90.0 }]
```

---

## Point (`point`), Directional (`directional`) & Constant (`constant`) Emitters {#point} {#directional} {#constant}

- **`point`** <span class="plugin-badge">type = "point"</span>: Isotropic point light at `position = [x, y, z]` with radiant `intensity = [r, g, b]`, attenuated by \\(1 / d^2\\).
- **`directional`** <span class="plugin-badge">type = "directional"</span>: Distant collimated light along `direction = [dx, dy, dz]` with `radiance = [r, g, b]`.
- **`constant`** <span class="plugin-badge">type = "constant"</span>: Uniform \\(4\pi\\) environment light with `intensity = [r, g, b]` (used in white furnace energy-conservation tests).
