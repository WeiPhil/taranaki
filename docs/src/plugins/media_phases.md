# Participating Media (`[...medium]`) & Phase Functions

Participating media model volumetric absorption and scattering inside closed shapes (such as subsurface scattering in wax, jade, milk, or skin) or across the global scene volume (`scene_medium` on [`pathvol`](integrators.md#pathvol)).

<table>
  <tr>
    <td width="50%" align="center">
      <img src="../assets/gallery/subsurface_jade.png" alt="Volumetric Subsurface Scattering (Jade, Amber & Rose Quartz)" /><br />
      <sub>Forward-scattering <code>hg</code> <code>homogeneous</code> media inside <code>roughdielectric</code> boundaries</sub>
    </td>
    <td width="50%" align="center">
      <img src="../assets/gallery/mosquito_amber.png" alt="Prehistoric Mosquito in Volumetric Baltic Amber" /><br />
      <sub>Beer-Lambert volumetric absorption &amp; scattering in Baltic Amber</sub>
    </td>
  </tr>
</table>

---

## Homogeneous Medium (`homogeneous`) <span class="plugin-badge">type = "homogeneous"</span> {#homogeneous}

Models a spatially uniform participating medium parameterized by its absorption coefficient \\(\mu\_a\\), scattering coefficient \\(\mu\_s\\), and directional `phase_function`. The extinction coefficient is \\(\mu\_t = \mu\_a + \mu\_s\\), and Beer-Lambert transmittance along distance \\(t\\) is:

\\[T(t) = \exp(-\mu\_t \\, t)\\]

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `mu_a` | `Texture` / `Spectrum` / `Float` | `[0.0, 0.0, 0.0]` | Absorption coefficient \\(\mu\_a\\) (in \\(\text{m}^{-1}\\)) |
| `mu_s` | `Texture` / `Spectrum` / `Float` | `[1.0, 1.0, 1.0]` | Scattering coefficient \\(\mu\_s\\) (in \\(\text{m}^{-1}\\)) |
| `phase_function` | `PhaseFunctionConfig` | `isotropic` | Directional scattering phase function (`isotropic` or `hg`) |

### `.tnki` Example

```toml
[[accel.shapes]]
type = "obj"
filename = "../meshes/susanne.obj"

[accel.shapes.bsdf]
type = "roughdielectric"
alpha = [0.05, 0.05]
int_ior = 1.5
ext_ior = 1.000277

[accel.shapes.medium]
type = "homogeneous"
mu_a = [2.41, 14.35, 20.23]
mu_s = [82.0, 72.71, 73.89]

[accel.shapes.medium.phase_function]
type = "hg"
g = 0.7
```

---

## Phase Functions (`[...phase_function]`)

### Isotropic Phase Function (`isotropic`) <span class="plugin-badge">type = "isotropic"</span> {#isotropic}

Scatters light with equal probability into all directions over the \\(4\pi\\) sphere:

\\[p(\omega\_i, \omega\_o) = \frac{1}{4\pi}\\]

Takes no additional parameters (`type = "isotropic"`).

---

### Henyey-Greenstein Phase Function (`hg`) <span class="plugin-badge">type = "hg"</span> {#hg}

Models forward- or backward-peaked volumetric scattering ([Henyey & Greenstein 1941](https://ui.adsabs.harvard.edu/abs/1941ApJ....93...70H/abstract)) parameterized by the mean cosine anisotropy factor \\(g \in (-1, 1)\\):

\\[p(\cos\theta) = \frac{1}{4\pi} \frac{1 - g^2}{(1 + g^2 - 2g\cos\theta)^{3/2}}\\]

- \\(g > 0\\): Forward scattering (clouds, biological tissue, milk, marble).
- \\(g = 0\\): Reduces to `isotropic`.
- \\(g < 0\\): Backward scattering.

#### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `g` | `Float` | `0.0` | Asymmetry parameter \\(g \in (-1, 1)\\) |
