# Sensors (`[sensor]`), Films (`[sensor.film]`) & Reconstruction Filters (`[sensor.film.filter]`)

Sensors model the virtual camera that maps rays from the image plane into the 3D scene and accumulates radiance onto a `Film` using a 2D pixel reconstruction filter.

---

## Sensors (`[sensor]`)

| Plugin `type` | Class | Description |
| :--- | :--- | :--- |
| [`perspective`](#perspective) | `Perspective` | Ideal pinhole perspective camera |
| [`thinlens`](#thinlens) | `Thinlens` | Thin-lens camera with finite aperture for physical Depth of Field (DoF) |

### Perspective Camera (`perspective`) <span class="plugin-badge">type = "perspective"</span> {#perspective}

Models an ideal pinhole camera with horizontal field of view `fov` (in degrees) and camera-to-world transform `to_world` (typically specified using a `lookat` transform).

#### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `fov` | `Float` | `30.0` | Horizontal field of view in degrees \\(\in (0, 180)\\) |
| `to_world` | `Transform3Config` | `lookat([0,5,-5], [0,0,0], [0,1,0])` | Camera-to-world transform chain |
| `film` | `FilmConfig` | `960x540` | Nested `[sensor.film]` configuration |

#### `.tnki` Example

```toml
[sensor]
type = "perspective"
fov = 40.0
to_world = [
  { type = "lookat", origin = [3.55, 1.95, 1.65], target = [0.48, 0.16, -0.05], up = [0.0, 1.0, 0.0] },
]
```

---

### Thin-Lens Camera (`thinlens`) <span class="plugin-badge">type = "thinlens"</span> {#thinlens}

<div align="center">
  <img src="../assets/gallery/mosquito_amber.png" alt="Thin-Lens Macro Depth of Field" width="85%" />
</div>

Models a camera with a circular lens aperture of radius `aperture` focused at distance `focus_dist`. Rays are sampled uniformly across the circular aperture disk via concentric disk mapping, producing physically accurate optical bokeh and depth of field.

#### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `fov` | `Float` | `30.0` | Horizontal field of view in degrees |
| `aperture` | `Float` | `0.01` | Lens aperture radius in world units (`0.0` = pinhole) |
| `focus_dist` | `Float` | `1.0` | Distance from the lens to the plane of sharp focus |
| `shutter_start` | `Float` | `0.0` | Shutter open time |
| `shutter_end` | `Float` | `1.0` | Shutter close time |
| `to_world` | `Transform3Config` | `lookat` | Camera-to-world transform chain |
| `film` | `FilmConfig` | `960x540` | Nested `[sensor.film]` configuration |

#### `.tnki` Example

```toml
[sensor]
type = "thinlens"
fov = 35.0
aperture = 0.08
focus_dist = 3.85
to_world = [
  { type = "lookat", origin = [0.0, 1.2, 3.8], target = [0.0, 0.9, 0.0], up = [0.0, 1.0, 0.0] },
]
```

---

## Film (`[sensor.film]`) {#film}

Stores the high-dynamic-range pixel accumulation buffer and optional AOV channels, partitioned into \\(32 \times 32\\) image blocks for lock-free multithreaded rendering.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `width` | `UInt` | `960` | Output image width in pixels |
| `height` | `UInt` | `540` | Output image height in pixels |
| `output_format` | `DataFormat` | `"auto"` | Output color conversion (`"auto"`, `"srgb"`, `"xyz"`, `"raw3"`, etc.) |
| `crop_region` | `Option<Bbox2u>` | `None` | Optional pixel sub-rectangle `{ min = [x0, y0], max = [x1, y1] }` |
| `filter` | `RecFilterConfig` | `gaussian` | Nested `[sensor.film.filter]` reconstruction filter |

---

## Reconstruction Filters (`[sensor.film.filter]`)

### Gaussian Filter (`gaussian`) <span class="plugin-badge">type = "gaussian"</span> {#gaussian}

Evaluates a separable windowed Gaussian filter:

\\[w(x) = \max\\!\left(0, \\, \exp(-\alpha x^2) - \exp(-\alpha r^2)\right), \qquad \alpha = \frac{1}{2\sigma^2}\\]

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `radius` | `Float` | `2.0` | Filter support radius \\(r\\) in pixels |
| `std_dev` | `Float` | `0.5` | Gaussian standard deviation \\(\sigma\\) in pixels |

### Box / Mean Filter (`mean`) <span class="plugin-badge">type = "mean"</span> {#mean}

Uniform box filter over \\([-r, r]^2\\).

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `radius` | `Float` | `0.5` | Half-width \\(r\\) of the box support in pixels (`0.5` = 1-pixel box filter) |

```toml
[sensor.film]
width = 960
height = 540
output_format = "auto"

[sensor.film.filter]
type = "gaussian"
radius = 1.5
std_dev = 0.5
```
