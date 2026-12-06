# Textures (`[...albedo]`) & Measured Spectra

Textures provide spatially varying or constant spectral quantities for BSDF parameters (`albedo`, `eta`, `kappa`), emitters (`radiance`), and participating media (`mu_a`, `mu_s`).

---

## Overview of Available Texture Plugins

| Plugin `type` | Class | Description |
| :--- | :--- | :--- |
| [`constant`](#constant) | `ConstantSpectrum` | Spatially uniform RGB / uplifted spectrum |
| [`checkerboard`](#checkerboard) | `CheckerboardTexture` | Procedural 2D UV checkerboard pattern |
| [`bitmap`](#bitmap) | `BitmapTexture` | 2D image texture (`.png`, `.jpg`, `.exr`, `.hdr`) with 2D UV transform |

---

## Constant Spectrum (`constant`) <span class="plugin-badge">type = "constant"</span> {#constant}

Evaluates a spatially uniform color `rgb`. In `spectral` mode, `rgb` is automatically uplifted to a continuous Spectral Power Distribution (SPD) via Smits' (1999) algorithm using either smooth reflectance basis spectra (`spectrum_type = "reflectance"`) or D65 illuminant basis spectra (`spectrum_type = "illuminant"`).

> **Shorthand**: Any texture parameter can also be written inline as `albedo = [0.8, 0.5, 0.3]` or `albedo = 0.8` without a `[...]` sub-table.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `rgb` | `[Float; 3]` | `[0.5, 0.5, 0.5]` | Tristimulus RGB values |
| `spectrum_type` | `String` | `"reflectance"` | `"reflectance"` or `"illuminant"` *(alias: `type`)* |

---

## Procedural Checkerboard (`checkerboard`) <span class="plugin-badge">type = "checkerboard"</span> {#checkerboard}

Alternates between `color0` and `color1` across UV coordinates transformed by `transform`.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `color0` | `ConstantSpectrum` / `[Float; 3]` | `[0.3, 0.3, 0.3]` | First tile reflectance |
| `color1` | `ConstantSpectrum` / `[Float; 3]` | `[0.8, 0.8, 0.8]` | Second tile reflectance |
| `transform` | `Transform2Config` | Identity | 2D UV transform chain (`scaling`, `translation`, `rotation`) |

### `.tnki` Example

```toml
[accel.shapes.bsdf.albedo]
type = "checkerboard"
color0 = [0.4, 0.4, 0.4]
color1 = [0.2, 0.2, 0.2]
transform = [{ type = "scaling", scale = [10.0, 10.0] }]
```

---

## Bitmap Texture (`bitmap`) <span class="plugin-badge">type = "bitmap"</span> {#bitmap}

Evaluates a 2D image file (`filename`) with bilinear interpolation and periodic UV wrapping.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `filename` | `PathBuf` | `""` | Path to `.png`, `.jpg`, `.exr`, or `.hdr` texture |
| `rescale` | `Float` | `1.0` | Scalar multiplier applied to texture values |
| `format` | `DataFormat` | `"auto"` | Pixel format / color space (`"auto"`, `"srgb"`, `"raw3"`, etc.) |
| `transform` | `Transform2Config` | Identity | 2D UV transform chain |

### `.tnki` Example

```toml
[accel.shapes.bsdf.albedo]
type = "bitmap"
filename = "textures/wood_albedo.jpg"
rescale = 1.0
transform = [{ type = "scaling", scale = [2.0, 2.0] }]
```

---

## Measured Materials (`core/src/measured/`) {#measured-materials}

Taranaki bundles measured optical datasets in `data/materials/`:

### 1. Complex Conductor IOR (`eta` and `kappa`)
Used by `conductor`, `roughconductor`, `iridescentconductor`, `roughiridescentconductor`, and `multilayered*` layers:

| Symbol | Material | Symbol | Material | Symbol | Material |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `"Ag"` | Silver | `"Cr"` | Chromium | `"Ni"` | Nickel |
| `"Al"` | Aluminium | `"Cu"` | Copper | `"Pd"` | Palladium |
| `"Au"` | Gold | `"Fe"` | Iron | `"Pt"` | Platinum |
| `"Be"` | Beryllium | `"Hg"` | Mercury | `"Ti"` | Titanium |
| `"Co"` | Cobalt | `"Li"` | Lithium | `"W"` | Tungsten |

*(Over 40 elemental metals and alloys are available in `core/src/measured/ior.rs`.)*

### 2. Sellmeier Dispersive Dielectrics (`material` on `sellmeier`)
Measured 3-term Sellmeier coefficients stored in `data/materials/sellmeier.data`:

| Name | Material | Name | Material |
| :--- | :--- | :--- | :--- |
| `"bk7"` | Schott BK7 Borosilicate Crown Glass | `"carbon_disulfide"` | Carbon Disulfide (\\(\text{CS}\_2\\)) |
| `"quartz"` | Fused Silica / Quartz (\\(\text{SiO}\_2\\)) | `"carbon_tetrachloride"` | Carbon Tetrachloride (\\(\text{CCl}\_4\\)) |
| `"water"` | Distilled Water (\\(\text{H}\_2\text{O}\\)) | `"ethanol"` | Ethanol |
| `"heavy_water"` | Heavy Water (\\(\text{D}\_2\text{O}\\)) | `"methanol"` | Methanol |
| `"benzene"` | Benzene (\\(\text{C}\_6\text{H}\_6\\)) | `"toluene"` | Toluene |
| `"nitrobenzene"` | Nitrobenzene | `"chloroform"` | Chloroform |
