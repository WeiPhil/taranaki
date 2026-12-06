# BSDFs (`[...bsdf]`)

In Taranaki, Bidirectional Scattering Distribution Functions (BSDFs) characterize how light is reflected or transmitted by surfaces. Every shape defines a `[accel.shapes.bsdf]` table with a `type` identifier.

### Overview of Available BSDF Plugins

| Plugin `type` | Class | Description |
| :--- | :--- | :--- |
| [`diffuse`](#diffuse) | `Diffuse` | Smooth Lambertian diffuse reflector |
| [`principled`](#principled) | `Principled` | Disney Principled BSDF (Burley 2012/2015 / Mitsuba 3 `principled` formulation) |
| [`dielectric`](#dielectric) | `Dielectric` | Smooth specular dielectric interface (Fresnel reflection + Snell refraction) |
| [`roughdielectric`](#roughdielectric) | `RoughDielectric` | Microfacet dielectric (GGX or Beckmann, isotropic or anisotropic) |
| [`conductor`](#conductor) | `Conductor` | Smooth specular metallic reflector with complex IOR \\(\hat{\eta} = \eta + i\kappa\\) |
| [`roughconductor`](#roughconductor) | `RoughConductor` | Microfacet metallic reflector (GGX or Beckmann, isotropic or anisotropic) |
| [`sellmeier`](#sellmeier) | `Sellmeier` | Wavelength-dependent dispersive dielectric governed by the Sellmeier equation |
| [`roughplastic`](#roughplastic) | `RoughPlastic` | Rough dielectric coating over a diffuse substrate with internal scattering |
| [`iridescentdielectric`](#iridescentdielectric) | `IridescentDielectric` | Smooth dielectric with single-layer Airy thin-film interference |
| [`roughiridescentdielectric`](#roughiridescentdielectric) | `RoughIridescentDielectric` | Microfacet dielectric with single-layer Airy thin-film interference |
| [`iridescentconductor`](#iridescentconductor) | `IridescentConductor` | Smooth conductor with single-layer Airy thin-film interference |
| [`roughiridescentconductor`](#roughiridescentconductor) | `RoughIridescentConductor` | Microfacet conductor with single-layer Airy thin-film interference |
| [`multiiridescentdielectric`](#multiiridescentdielectric) | `MultiIridescentDielectric` | Smooth \\(N\\)-layer thin-film interference stack via transfer matrices |
| [`roughmultiiridescentdielectric`](#roughmultiiridescentdielectric) | `RoughMultiIridescentDielectric` | Microfacet \\(N\\)-layer thin-film interference stack (e.g. nacre / pearl) |
| [`multilayeredfast`](#multilayeredfast) | `MultiLayeredFast` | Belcour's fast position-free adding-doubling statistical moment layered BSDF |
| [`multilayeredref`](#multilayeredref) | `MultiLayeredRef` | Stochastic Monte Carlo random-walk reference multi-layered BSDF |
| [`normalmap`](#normalmap) | `NormalMap` | Tangent-space normal map modifier wrapping a nested BSDF |
| [`bumpmap`](#bumpmap) | `BumpMap` | Scalar heightfield finite-difference bump map modifier wrapping a nested BSDF |
| [`doublesided`](#doublesided) | `DoubleSided` | Two-sided BSDF adapter (symmetric or distinct front/back BSDFs) |
| [`null`](#null) | `Null` | Transparent Dirac pass-through boundary for participating media |

---

## Smooth Diffuse (`diffuse`) <span class="plugin-badge">type = "diffuse"</span> {#diffuse}

Models an ideal Lambertian diffuse surface that scatters incident light equally into all outgoing directions in the upper hemisphere:

\\[f\_r(\omega\_i, \omega\_o) = \frac{\rho}{\pi}\\]

Importance sampling draws cosine-weighted hemisphere directions with PDF \\(p(\omega\_o) = \frac{\cos\theta\_o}{\pi}\\).

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `albedo` | `Texture` / `Spectrum` / `Float` | `[0.5, 0.5, 0.5]` | Diffuse reflectance \\(\rho \in [0, 1]\\) (scalar, RGB array, or `[...bsdf.albedo]` texture table) |

### `.tnki` Example

```toml
[accel.shapes.bsdf]
type = "diffuse"
albedo = [0.725, 0.71, 0.68]
```

---

## Smooth Dielectric (`dielectric`) <span class="plugin-badge">type = "dielectric"</span> {#dielectric}

Models an optically smooth interface between two dielectrics with refractive indices \\(\eta\_{\text{ext}}\\) and \\(\eta\_{\text{int}}\\) (such as air and glass or water). Reflection and refraction probabilities follow the exact unpolarized Fresnel equations, including Total Internal Reflection (TIR) and \\(\eta^2\\) radiance solid-angle compression.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `int_ior` | `Float` | `1.5046` | Interior index of refraction (default: BK7 borosilicate glass) |
| `ext_ior` | `Float` | `1.000277` | Exterior index of refraction (default: air at STP) |

### `.tnki` Example

```toml
[accel.shapes.bsdf]
type = "dielectric"
int_ior = 1.5046
ext_ior = 1.000277
```

---

## Rough Dielectric (`roughdielectric`) <span class="plugin-badge">type = "roughdielectric"</span> {#roughdielectric}

Models a rough translucent dielectric interface (such as frosted or etched glass) using microfacet theory ([Walter et al. 2007](https://www.cs.cornell.edu/~srm/publications/EGSR07-btdf.pdf)) with Smith's separable shadowing-masking function \\(G(\omega\_i, \omega\_o, \omega\_m)\\) and visible normal (VNDF) importance sampling.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `distribution` | `String` | `"ggx"` | Microfacet normal distribution: `"ggx"` (Trowbridge-Reitz) or `"beckmann"` |
| `alpha` | `Float` or `[Float; 2]` | `[0.1, 0.1]` | Isotropic roughness \\(\alpha\\) or anisotropic \\([\alpha\_u, \alpha\_v]\\) |
| `int_ior` | `Float` | `1.5046` | Interior index of refraction |
| `ext_ior` | `Float` | `1.000277` | Exterior index of refraction |

### `.tnki` Example

```toml
[accel.shapes.bsdf]
type = "roughdielectric"
distribution = "ggx"
alpha = [0.08, 0.08]
int_ior = 1.5046
ext_ior = 1.000277
```

---

## Smooth Conductor (`conductor`) <span class="plugin-badge">type = "conductor"</span> {#conductor}

Models a perfectly smooth mirror-like metallic surface with complex index of refraction \\(\hat{\eta} = \eta + i\kappa\\). Both `eta` and `kappa` accept RGB arrays, textures, or measured chemical symbol strings (e.g., `"Au"`, `"Ag"`, `"Cu"`, `"Al"`).

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `eta` | `Texture` / `Spectrum` / `Material` | `[0.0, 0.0, 0.0]` | Real part of the complex IOR \\(\eta\\) (or measured material name, e.g. `"Au"`) |
| `kappa` | `Texture` / `Spectrum` / `Material` | `[1.0, 1.0, 1.0]` | Imaginary part (extinction coefficient) \\(\kappa\\) (or measured material name, e.g. `"Au"`) |

### `.tnki` Example

```toml
[accel.shapes.bsdf]
type = "conductor"
eta = "Au"
kappa = "Au"
```

---

## Rough Conductor (`roughconductor`) <span class="plugin-badge">type = "roughconductor"</span> {#roughconductor}

Models a rough or brushed metallic surface using microfacet theory with exact complex Fresnel reflectance \\(F(\omega\_i \cdot \omega\_m, \eta, \kappa)\\) and visible normal distribution (VNDF) sampling.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `distribution` | `String` | `"ggx"` | Microfacet distribution: `"ggx"` or `"beckmann"` |
| `alpha` | `Float` or `[Float; 2]` | `[0.1, 0.1]` | Isotropic roughness \\(\alpha\\) or anisotropic \\([\alpha\_u, \alpha\_v]\\) |
| `eta` | `Texture` / `Spectrum` / `Material` | `[0.0, 0.0, 0.0]` | Real part of complex IOR \\(\eta\\) (or measured material symbol) |
| `kappa` | `Texture` / `Spectrum` / `Material` | `[1.0, 1.0, 1.0]` | Extinction coefficient \\(\kappa\\) (or measured material symbol) |

### `.tnki` Example

```toml
[accel.shapes.bsdf]
type = "roughconductor"
distribution = "ggx"
alpha = [0.15, 0.03]
eta = "Cu"
kappa = "Cu"
```

---

## Sellmeier Dispersive Dielectric (`sellmeier`) <span class="plugin-badge">type = "sellmeier"</span> <span class="mode-badge-spectral">Spectral</span> {#sellmeier}

<div align="center">
  <img src="../assets/gallery/prism_sellmeier.png" alt="Dispersive Sellmeier Prism" width="75%" />
</div>

Models a smooth dielectric whose refractive index \\(n(\lambda)\\) varies continuously with wavelength \\(\lambda\\) (in micrometers \\(\mu\text{m}\\)) according to the empirical 3-term **Sellmeier dispersion equation**:

\\[n^2(\lambda) = 1 + \sum\_{i=1}^{3} \frac{B\_i \lambda^2}{\lambda^2 - C\_i}\\]

In **Hero-Wavelength Spectral** mode (`taranaki-spectral` / `taranaki-cli-spectral`), refraction directions depend on the hero wavelength \\(\lambda\_0\\), splitting white light into physical spectral caustics and rainbows. In `rgb` mode, a fixed reference wavelength \\(\lambda = 587.6\text{ nm}\\) (Helium d-line) is used.

You may specify either a named `material` from [Measured Materials](textures_spectra.md#measured-materials) (such as `"bk7"`, `"quartz"`, `"benzene"`, `"carbon_disulfide"`, `"water"`) **or** custom 3-element coefficient vectors `b` and `c`.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `material` | `Option<Material>` | `"bk7"` | Named Sellmeier material preset (automatically cleared when `b` and `c` are specified) |
| `b` | `Option<[Float; 3]>` | `None` | Custom dimensionless Sellmeier \\(B\_1, B\_2, B\_3\\) coefficients |
| `c` | `Option<[Float; 3]>` | `None` | Custom Sellmeier resonance wavelengths squared \\(C\_1, C\_2, C\_3\\) (in \\(\mu\text{m}^2\\)) |
| `ext_ior` | `Float` | `1.000277` | Exterior medium index of refraction |

### `.tnki` Examples

```toml
# Using a measured material preset:
[accel.shapes.bsdf]
type = "sellmeier"
material = "carbon_disulfide"
ext_ior = 1.000277

# Or using custom high-dispersion flint glass coefficients:
[accel.shapes.bsdf]
type = "sellmeier"
b = [1.62, 0.0, 0.0]
c = [0.068, 0.0, 0.0]
ext_ior = 1.000277
```

---

## Rough Plastic (`roughplastic`) <span class="plugin-badge">type = "roughplastic"</span> {#roughplastic}

Models a diffuse dielectric substrate coated with a rough dielectric varnish layer, accounting for Fresnel transmission into the substrate, internal diffuse reflection, and internal diffuse Fresnel reflectance.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `distribution` | `String` | `"ggx"` | Microfacet distribution: `"ggx"` or `"beckmann"` |
| `alpha` | `Float` or `[Float; 2]` | `[0.1, 0.1]` | Coating surface roughness |
| `int_ior` | `Float` | `1.5046` | Coating interior IOR |
| `ext_ior` | `Float` | `1.000277` | Exterior medium IOR |
| `albedo` | `Texture` / `Spectrum` | `[0.5, 0.5, 0.5]` | Diffuse substrate reflectance |

---

## Disney Principled BSDF (`principled`) <span class="plugin-badge">type = "principled"</span> {#principled}

<div align="center">
  <img src="../assets/gallery/principled_bot.png" alt="Disney Principled BSDF" width="75%" />
</div>

Implements the **Disney Principled BSDF** following [Burley (2012)](https://media.disneyanimation.com/uploads/production/publication_asset/48/asset/s2012_pbs_disney_brdf_notes_v3.pdf), [Burley (2015)](https://blog.selfshadow.com/publications/s2015-shading-course/burley/s2015_pbs_disney_bsdf_notes.pdf), and the Mitsuba 3 `principled` formulation (without volumetric BSSRDF subsurface scattering). It combines an artist-friendly, physically grounded set of lobes into a single unified material model:

1. **Diffuse, Grazing Retro-Reflection & Flatness**: Schlick-weighted Burley diffuse response with roughness-driven grazing retro-reflection (\\(F\_{D90}\\)) blended with Hanrahan-Krueger fake thin subsurface scattering (`flatness`).
2. **Sheen**: Grazing-angle cloth/velvet highlight tinted toward `base_color` via `sheen_tint`.
3. **Anisotropic Main Specular Reflection**: Trowbridge-Reitz (GGX) microfacet reflection with visible normal (VNDF) importance sampling, blending dielectric Fresnel reflection (with `eta` and `spec_tint`) and metallic conductor Schlick Fresnel (`metallic`).
4. **Rough Specular Transmission**: Microfacet GGX dielectric refraction (`spec_trans > 0.0`) with Beer-like \\(\sqrt{\text{base\\\_color}}\\) transmittance scaling and \\(\eta^2\\) radiance compression.
5. **Clearcoat**: Secondary isotropic Generalized-Trowbridge-Reitz (\\(\text{GTR}\_1\\) / Berry) clearcoat varnish lobe (`clearcoat > 0.0`, `clearcoat_gloss`) with fixed IOR \\(\eta = 1.5\\) and Smith GGX masking-shadowing (\\(\alpha\_g = 0.25\\)).

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `base_color` | `Texture` / `Spectrum` | `[0.5, 0.5, 0.5]` | Base surface color / reflectance (alias: `albedo`) |
| `roughness` | `Texture` / `Float` | `0.5` | Perceptual surface roughness \\(r \in [0, 1]\\) (\\(\alpha = r^2\\)). Supports scalar floats, grayscale textures, or packed ARM/ORM maps (`G` channel) |
| `anisotropic` | `Float` | `0.0` | Anisotropy degree \\(\in [0, 1]\\) stretching roughness along the tangent axis |
| `metallic` | `Texture` / `Float` | `0.0` | Metallicness \\(\in [0, 1]\\) (`0.0` = dielectric / transmissive, `1.0` = pure conductor). Supports scalar floats, grayscale textures, or packed ARM/ORM maps (`B` channel) |
| `spec_trans` | `Float` | `0.0` | Specular dielectric transmission weight \\(\in [0, 1]\\) (alias: `specular_transmission`) |
| `eta` | `Float` | `1.5` | Relative interior index of refraction \\(\eta\_{\text{int}} / \eta\_{\text{ext}}\\) (aliases: `ior`, `int_ior`) |
| `spec_tint` | `Float` | `0.0` | Tints dielectric specular reflection at normal incidence toward `base_color` (alias: `specular_tint`) |
| `sheen` | `Float` | `0.0` | Grazing-angle cloth/velvet sheen weight \\(\in [0, 1]\\) |
| `sheen_tint` | `Float` | `0.0` | Tints the sheen lobe from white (`0.0`) toward `base_color` (`1.0`) |
| `flatness` | `Float` | `0.0` | Blends between Burley diffuse (`0.0`) and Hanrahan-Krueger fake thin-subsurface (`1.0`) |
| `clearcoat` | `Float` | `0.0` | Secondary \\(\text{GTR}\_1\\) clearcoat varnish weight |
| `clearcoat_gloss` | `Float` | `1.0` | Clearcoat glossiness \\(\in [0, 1]\\) (`0.0` = satin \\(\alpha\_c = 0.1\\), `1.0` = mirror gloss \\(\alpha\_c = 0.001\\)) |

### `.tnki` Example

```toml
[accel.shapes.bsdf]
type = "principled"
base_color = [0.78, 0.10, 0.08]
roughness = 0.28
anisotropic = 0.25
metallic = 0.35
spec_tint = 0.6
sheen = 0.3
sheen_tint = 0.5
flatness = 0.2
clearcoat = 1.0
clearcoat_gloss = 0.92
```

---

## Airy Thin-Film Iridescent BSDFs <span class="mode-badge-spectral">Spectral &amp; RGB</span> {#iridescent}

<div align="center">
  <img src="../assets/gallery/iridescent_bot.png" alt="Airy Thin-Film Iridescent Conductor" width="75%" />
</div>

Taranaki implements four single-layer **Airy thin-film interference** BSDFs (`core/src/bsdfs/iridescent/`) that model optical path length differences \\(\Delta = 2 \eta\_{\text{film}} d \cos\theta\_{\text{film}}\\) and multiple internal wave reflections inside a nanometer-scale dielectric film of thickness \\(d\\) (in \\(\text{nm}\\)) and refractive index \\(\eta\_{\text{film}}\\):

1. **`iridescentdielectric`** <span class="plugin-badge">type = "iridescentdielectric"</span> — Smooth thin-film dielectric (e.g., soap bubbles).
2. **`roughiridescentdielectric`** <span class="plugin-badge">type = "roughiridescentdielectric"</span> — Microfacet thin-film dielectric.
3. **`iridescentconductor`** <span class="plugin-badge">type = "iridescentconductor"</span> — Smooth thin-film coated metal.
4. **`roughiridescentconductor`** <span class="plugin-badge">type = "roughiridescentconductor"</span> — Microfacet thin-film coated metal (e.g., anodized titanium, heated steel, beetle carapaces).

### Parameters (`iridescentdielectric` / `roughiridescentdielectric`) {#iridescentdielectric} {#roughiridescentdielectric}

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `eta_ext` | `Float` | `1.000277` | Exterior medium IOR |
| `eta_film` | `Float` | `1.5046` | Thin-film layer IOR |
| `film_thickness` | `Float` | `400.0` | Thin-film thickness \\(d\\) in nanometers (\\(\text{nm}\\)) |
| `eta_base` | `Float` | `1.000277` | Base dielectric substrate IOR |
| `distribution` | `String` | `"ggx"` | *(Rough only)* `"ggx"` or `"beckmann"` |
| `alpha` | `Float` or `[Float; 2]` | `[0.1, 0.1]` | *(Rough only)* Microfacet roughness |

### Parameters (`iridescentconductor` / `roughiridescentconductor`) {#iridescentconductor} {#roughiridescentconductor}

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `eta_ext` | `Float` | `1.000277` | Exterior medium IOR |
| `eta_film` | `Float` | `1.5046` | Thin-film layer IOR |
| `film_thickness` | `Float` | `400.0` | Thin-film thickness \\(d\\) in nanometers (\\(\text{nm}\\)) |
| `eta_base` | `Texture` / `Spectrum` / `Material` | `[1.0, 1.0, 1.0]` | Base conductor real IOR \\(\eta\_{\text{base}}\\) |
| `kappa_base` | `Texture` / `Spectrum` / `Material` | `[0.5, 0.5, 0.5]` | Base conductor extinction coefficient \\(\kappa\_{\text{base}}\\) |
| `distribution` | `String` | `"ggx"` | *(Rough only)* `"ggx"` or `"beckmann"` |
| `alpha` | `Float` or `[Float; 2]` | `[0.1, 0.1]` | *(Rough only)* Microfacet roughness |

### `.tnki` Example (`roughiridescentconductor`)

```toml
[accel.shapes.bsdf]
type = "roughiridescentconductor"
distribution = "ggx"
alpha = [0.1, 0.1]
eta_ext = 1.000277
eta_film = 1.39
film_thickness = 505.0
eta_base = [1.65, 0.90, 0.55]
kappa_base = [6.2, 4.9, 4.1]
```

---

## Multi-Layer Transfer-Matrix Iridescence (`multiiridescentdielectric` & `roughmultiiridescentdielectric`) <span class="mode-badge-spectral">Spectral &amp; RGB</span> {#multiiridescentdielectric} {#roughmultiiridescentdielectric}

<div align="center">
  <img src="../assets/gallery/final_pearl.png" alt="7-Layer Nacreous Pearl Interference" width="60%" />
</div>

Evaluates coherent wave interference across an arbitrary stack of \\(N\\) dielectric thin films using \\(2 \times 2\\) **optical transfer matrices** for both \\(s\\)- and \\(p\\)-polarizations. The first and last entries in `layers` represent the semi-infinite exterior and interior media (`thickness = 0.0`), while intermediate entries specify the alternating high/low \\(\eta\\) interference layers (such as aragonite platelets and conchiolin in nacre/pearls or dichroic Bragg mirrors).

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `layers` | `Vec<ThinFilmLayer>` | 3 layers | Ordered list of `{ eta = ..., thickness = ... }` layers (in \\(\text{nm}\\)) from exterior to substrate |
| `distribution` | `String` | `"ggx"` | *(Rough only)* `"ggx"` or `"beckmann"` |
| `alpha` | `Float` or `[Float; 2]` | `[0.1, 0.1]` | *(Rough only)* Microfacet roughness |

### `.tnki` Example (7-Layer Nacreous Pearl Coating)

```toml
[accel.shapes.bsdf]
type = "roughmultiiridescentdielectric"
distribution = "ggx"
alpha = [0.2, 0.2]
layers = [
  { eta = 1.000277, thickness = 0.0 },
  { eta = 1.68,     thickness = 350.0 },
  { eta = 1.34,     thickness = 410.0 },
  { eta = 1.68,     thickness = 330.0 },
  { eta = 1.34,     thickness = 380.0 },
  { eta = 1.68,     thickness = 400.0 },
  { eta = 1.34,     thickness = 0.0 },
]
```

---

## Multilayered BSDFs (`multilayeredfast` & `multilayeredref`) {#multilayeredfast} {#multilayeredref}

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../assets/gallery/multilayered_fast_ibl.png" alt="MultiLayeredFast IBL" /><br />
      <sub><code>multilayeredfast</code> (Belcour 2018 Adding-Doubling)</sub>
    </td>
    <td width="50%" align="center">
      <img src="../assets/gallery/multilayered_aniso.png" alt="MultiLayeredRef Anisotropic" /><br />
      <sub><code>multilayeredref</code> (Stochastic Random-Walk Reference)</sub>
    </td>
  </tr>
</table>

Taranaki provides two complementary multi-layered microfacet BSDFs (`core/src/bsdfs/multilayered/`):

1. **`multilayeredfast`** <span class="plugin-badge">type = "multilayeredfast"</span> — Implements [Belcour (2018) *"Efficient Rendering of Layered Materials using an Atomic Decomposition with Statistical Operators"*](https://belcour.github.io/blog/research/publication/2018/05/05/brdf-realtime-layered.html), using adding-doubling over directional statistical moments to synthesize equivalent GGX lobes in a single pass.
2. **`multilayeredref`** <span class="plugin-badge">type = "multilayeredref"</span> — Implements an unbiased stochastic Monte Carlo random-walk through the microfacet layer stack (`max_bounces` internal bounces) as a ground-truth reference.

Each entry in `layers` has `{ alpha, eta, kappa }`. Setting `kappa = [0.0, 0.0, 0.0]` treats the interface as a dielectric coating with refractive index `eta`; non-zero `kappa` treats the interface as a metallic conductor.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `eta_ext` | `Float` | `1.0` | Exterior medium refractive index |
| `layers` | `Vec<BsdfLayer>` | 1 layer | Ordered top-to-bottom stack of `{ alpha, eta, kappa }` microfacet interfaces |
| `distribution` | `String` | `"ggx"` | *(`multilayeredref` only)* `"ggx"` or `"beckmann"` |
| `max_bounces` | `Int` | `100` | *(`multilayeredref` only)* Maximum internal layer bounces before termination |

### `.tnki` Example

```toml
[accel.shapes.bsdf]
type = "multilayeredfast"
eta_ext = 1.000277

# Layer 0 (top): Clearcoat dielectric (kappa = 0)
[[accel.shapes.bsdf.layers]]
alpha = [0.05, 0.05]
eta = [1.5, 1.5, 1.5]
kappa = [0.0, 0.0, 0.0]

# Layer 1 (base): Anisotropic brushed gold conductor
[[accel.shapes.bsdf.layers]]
alpha = [0.2, 0.001]
eta = "Au"
kappa = "Au"
```

---

## Normal Map (`normalmap`) & Bump Map (`bumpmap`) {#normalmap} {#bumpmap}

Perturbs the shading frame normal \\(\mathbf{n}\_s\\) before delegating BSDF evaluation and sampling to a nested `bsdf`:

- **`normalmap`** <span class="plugin-badge">type = "normalmap"</span>: Reads tangent-space RGB normals from `bitmap` (`[0, 1] \to [-1, 1]`).
- **`bumpmap`** <span class="plugin-badge">type = "bumpmap"</span>: Computes finite-difference UV heightfield gradients \\((u \pm \epsilon, v \pm \epsilon)\\) from `bitmap`.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `bitmap` | `BitmapTextureConfig` | Default | Tangent-space normal map or scalar heightfield texture |
| `bsdf` | `BsdfConfig` | `diffuse` | Nested base BSDF evaluated in the perturbed shading frame |
| `strategy` | `String` | `"left"` | *(`normalmap` only)* Handedness convention (`"left"` or `"right"`) |
| `epsilon` | `Float` | `0.001` | *(`bumpmap` only)* UV finite-difference step size \\(\epsilon\\) |

---

## Double-Sided (`doublesided`) & Null (`null`) {#doublesided} {#null}

- **`doublesided`** <span class="plugin-badge">type = "doublesided"</span>: Flips the shading normal when a ray strikes the back face (\\(\cos\theta\_i < 0\\)), using `bsdf` on the front side and `back_bsdf` (or `bsdf` if `back_bsdf` is omitted) on the back side.
- **`null`** <span class="plugin-badge">type = "null"</span>: Completely transparent Dirac pass-through BSDF used on closed meshes that bound a participating `medium` without refractive bending at the boundary.
