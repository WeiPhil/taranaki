<div align="center">
  <img src="docs/src/assets/logo.png" alt="Taranaki Logo" width="128" height="128" />
  <h1>Taranaki</h1>
  <p><strong>A Physically-Based Spectral &amp; RGB Monte Carlo Renderer in Rust</strong></p>
  <p>
    <a href="https://weiphil.github.io/taranaki/"><img src="https://img.shields.io/badge/docs-GitHub%20Pages-blue?style=flat-square&logo=read-the-docs" alt="Documentation" /></a>
    <a href="https://github.com/weiphil/taranaki/actions/workflows/ci.yml"><img src="https://github.com/weiphil/taranaki/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
    <img src="https://img.shields.io/badge/language-Rust-dea584?style=flat-square&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/modes-RGB%20%7C%20Spectral%20%7C%20f64-success?style=flat-square" alt="Modes" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="License: MIT" /></a>
  </p>
</div>

---

**Taranaki** is a physically-based Monte Carlo light transport renderer written in Rust. It combines compile-time **RGB** and **Hero-Wavelength Spectral** rendering modes (with Sellmeier dispersion, measured complex conductor IOR, and Airy / transfer-matrix thin-film interference), the Disney Principled BSDF, position-free and stochastic multilayered BSDFs, volumetric subsurface scattering, Primary Sample Space Metropolis Light Transport, a $\chi^2$ / Student's $t$-test statistical verification harness, and an interactive **egui + OpenGL** desktop GUI for live scene editing.

📖 **[Online Documentation & Scene Reference →](https://weiphil.github.io/taranaki/)** *(or run `mdbook serve docs --open` locally)*

---

## Gallery

<table>
  <tr>
    <td colspan="2" align="center">
      <a href="data/scenes/bmw27/bmw27.tnki"><img src="docs/src/assets/gallery/bmw27_hero.png" alt="BMW27 — Blender Cycles Demo Scene (Mike Pan)" /></a><br />
      <strong>BMW27 — Automotive Studio (Blender Cycles Demo · 700K Triangles)</strong><br />
      <sub><a href="data/scenes/bmw27/bmw27.tnki"><code>bmw27.tnki</code></a> · <code>principled</code> clearcoat metallic paint + <code>roughconductor</code> + <code>bumpmap</code> + <code>thinlens</code> (1024 spp)</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <a href="data/scenes/subsurface_jade/subsurface_jade.tnki"><img src="docs/src/assets/gallery/subsurface_jade.png" alt="Imperial Jade Dragon, Honey-Amber Angel & Rose-Quartz Buddha (Volumetric Subsurface Scattering)" /></a><br />
      <strong>Volumetric Subsurface Scattering (Jade, Amber &amp; Rose Quartz)</strong><br />
      <sub><a href="data/scenes/subsurface_jade/subsurface_jade.tnki"><code>subsurface_jade.tnki</code></a> · <code>pathvol</code> + <code>homogeneous</code> + <code>hg</code> + <code>roughdielectric</code> (1024 spp)</sub>
    </td>
    <td width="50%" align="center">
      <a href="data/scenes/mosquito_amber/mosquito_amber.tnki"><img src="docs/src/assets/gallery/mosquito_amber.png" alt="Prehistoric Mosquito in Volumetric Baltic Amber" /></a><br />
      <strong>Prehistoric Mosquito in Volumetric Baltic Amber</strong><br />
      <sub><a href="data/scenes/mosquito_amber/mosquito_amber.tnki"><code>mosquito_amber.tnki</code></a> · <code>pathvol</code> + <code>homogeneous</code> + <code>normalmap</code> + <code>thinlens</code> (1024 spp)</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <a href="data/scenes/sponza/sponza.tnki"><img src="docs/src/assets/gallery/sponza_atrium.png" alt="The Sponza Palace Atrium (Khronos PBR glTF)" /></a><br />
      <strong>The Sponza Palace Atrium (Khronos PBR glTF)</strong><br />
      <sub><a href="data/scenes/sponza/sponza.tnki"><code>sponza.tnki</code></a> · 69 PBR Textures · <code>principled</code> + <code>normalmap</code> + <code>collimated</code></sub>
    </td>
    <td width="50%" align="center">
      <a href="data/scenes/polyhaven/gothic_hall/gothic_hall.tnki"><img src="docs/src/assets/gallery/polyhaven_gothic_hall.png" alt="Gothic Alchemist's Banquet & Armory Hall" /></a><br />
      <strong>Gothic Alchemist's Banquet &amp; Armory Hall</strong><br />
      <sub><a href="data/scenes/polyhaven/gothic_hall/gothic_hall.tnki"><code>gothic_hall.tnki</code></a> · 20+ Poly Haven CC0 Models · <code>principled</code> + <code>dielectric</code> + <code>bvh</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <a href="data/scenes/polyhaven/vintage_office/vintage_office.tnki"><img src="docs/src/assets/gallery/polyhaven_office.png" alt="Architect & Collector's Office (Poly Haven CC0)" /></a><br />
      <strong>Architect &amp; Collector's Office (22+ Poly Haven CC0 Models)</strong><br />
      <sub><a href="data/scenes/polyhaven/vintage_office/vintage_office.tnki"><code>vintage_office.tnki</code></a> · <code>principled</code> + <code>normalmap</code> + <code>dielectric</code> + <code>thinlens</code></sub>
    </td>
    <td width="50%" align="center">
      <a href="data/scenes/polyhaven/chinese_salon/chinese_salon.tnki"><img src="docs/src/assets/gallery/polyhaven_chinese_salon.png" alt="Imperial Chinese Tea Salon & Scholar's Pavilion" /></a><br />
      <strong>Imperial Chinese Tea Salon &amp; Scholar's Pavilion</strong><br />
      <sub><a href="data/scenes/polyhaven/chinese_salon/chinese_salon.tnki"><code>chinese_salon.tnki</code></a> · 20+ Poly Haven CC0 Models · <code>principled</code> + <code>normalmap</code> + <code>thinlens</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <a href="data/scenes/iridescence/material_preview_iridescent.tnki"><img src="docs/src/assets/gallery/iridescent_bot.png" alt="Spectral Thin-Film Iridescence" /></a><br />
      <strong>Hero-Wavelength Thin-Film Iridescence</strong><br />
      <sub><a href="data/scenes/iridescence/material_preview_iridescent.tnki"><code>material_preview_iridescent.tnki</code></a> · <code>roughiridescentconductor</code> (Spectral)</sub>
    </td>
    <td width="50%" align="center">
      <a href="data/scenes/prism/prism.tnki"><img src="docs/src/assets/gallery/prism_sellmeier.png" alt="Dispersive Sellmeier Prism" /></a><br />
      <strong>Wavelength-Dependent Sellmeier Dispersion</strong><br />
      <sub><a href="data/scenes/prism/prism.tnki"><code>prism.tnki</code></a> · <code>sellmeier</code> + <code>bvh</code> (4096 spp Spectral)</sub>
    </td>
  </tr>
</table>

*Explore additional showcase scenes—including the Botanical Patisserie, Industrial Workshop, and material studies—in the [Online Documentation](https://weiphil.github.io/taranaki/).*

---

## Interactive Desktop GUI

<div align="center">
  <img src="docs/src/assets/gallery/gui_preview.png" alt="Taranaki Interactive egui + OpenGL Desktop GUI rendering BMW27" />
  <br />
  <sub><code>taranaki-rgb</code> progressively rendering <code>bmw27.tnki</code> with live multi-threaded block indicators, AOV selection, 6-DoF FlyCam, and the hierarchical Scene Editor</sub>
</div>

---

## Highlights

- **RGB & Hero-Wavelength Spectral Rendering**: Compile-time selection between tristimulus `rgb` and 4-wavelength `spectral` path tracing with Smits RGB-to-spectral uplifting and optional `double_precision` (`f64`).
- **Advanced Surface & Layered Materials**:
  - Disney Principled BSDF (`principled` with Burley diffuse, flatness, sheen, anisotropic GGX specular reflection/transmission, and $\text{GTR}_1$ clearcoat).
  - Smooth and rough dielectrics/conductors (Beckmann & GGX), dispersive glass (`sellmeier`), rough plastic (`roughplastic`), diffuse (`diffuse`), and normal/bump mapping (`normalmap`, `bumpmap`).
  - Single- and multi-layer thin-film iridescence (`*iridescent*`) using Airy summation and transfer-matrix optics.
  - Position-free adding-doubling (`multilayeredfast`) and stochastic random-walk (`multilayeredref`) layered BSDFs.
- **Light Transport, Volumes & Acceleration**:
  - Unidirectional path tracing (`path`, `pathnee`, `pathbsdf`), volumetric path tracing (`pathvol`) with homogeneous participating media (`isotropic` and Henyey-Greenstein `hg` phase functions), and Primary Sample Space MLT (`pssmlt`).
  - Surface Area Heuristic (SAH) `bvh` and `kdtree` acceleration structures, instanced geometry, thin-lens depth of field (`thinlens`), and 2D hierarchical mipmap warping for HDR environment maps.
- **Interactive Desktop GUI (`taranaki-gui`) & Statistical Verification**:
  - Progressive block rendering in an OpenGL viewport with exposure/tone-mapping controls, AOV channel inspection, 6-DoF flycam navigation, and live `.tnki` scene tree editing.
  - Automated $\chi^2$, Student's $t$-test, and white-furnace energy-conservation test suites across both RGB and spectral builds.

---

## Quick Start

Cargo aliases are defined in [`.cargo/config.toml`](.cargo/config.toml) for building and running from the workspace root:

```bash
# Launch the interactive GUI (release mode)
cargo gui-rgb
cargo gui-spectral

# Render a built-in scene from the CLI (release mode)
cargo cli-rgb data/scenes/cbox/cbox.tnki -o cbox.png
cargo cli-spectral data/scenes/prism/prism.tnki -o prism.png

# Run unit & statistical test suites (Chi-Squared, Student's t-test, white furnace)
cargo test-rgb
cargo test-spectral
```

You can also pass feature flags directly to Cargo (for example, enabling `double_precision`):

```bash
cargo run -p taranaki-gui --release --bin taranaki-rgb --features="rgb double_precision"
cargo run -p taranaki-cli --release --bin taranaki-cli-spectral --features="spectral double_precision"
```

On Linux, install the required windowing packages before building `taranaki-gui`:

```bash
sudo apt install libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libspeechd-dev libxkbcommon-dev libssl-dev
```

---

## Reproducing Showcase Scenes

To keep the Git repository lightweight, heavy third-party meshes and textures for the external showcase scenes are excluded via `.gitignore` and fetched automatically on demand using the Python scripts in [`tools/`](tools/) *(requires Python 3 and `numpy`; Blender is additionally required for the `.blend` BMW27 export)*:

```bash
# BMW27 — Official Blender Cycles Demo Scene (requires Blender on PATH or --blender)
python -m tools.port_bmw27_scene
cargo cli-rgb data/scenes/bmw27/bmw27.tnki -o bmw27.png

# Volumetric Subsurface Scattering (Jade Dragon, Amber Lucy, Rose-Quartz Buddha)
python -m tools.build_subsurface_jade_scene
cargo cli-rgb data/scenes/subsurface_jade/subsurface_jade.tnki -o subsurface_jade.png

# Prehistoric Mosquito in Volumetric Baltic Amber
python -m tools.port_mosquito_amber_scene
cargo cli-rgb data/scenes/mosquito_amber/mosquito_amber.tnki -o mosquito_amber.png

# Khronos PBR Sponza Atrium
python -m tools.port_sponza_scene
cargo cli-rgb data/scenes/sponza/sponza.tnki -o sponza.png

# Poly Haven CC0 Multi-Asset Architectural Interiors
python -m tools.build_office_scene
python -m tools.build_diversified_scenes
cargo cli-rgb data/scenes/polyhaven/vintage_office/vintage_office.tnki -o office.png
```

---

## Workspace Structure

- **`core/` (`taranaki-core`)**: Core rendering library (integrators, BSDFs, participating media, spectra, acceleration structures, `.tnki` TOML parser, and `egui` inspector widgets).
- **`gui/` (`taranaki-gui`)**: Interactive OpenGL + `egui` desktop application (`taranaki-rgb`, `taranaki-spectral`).
- **`cli/` (`taranaki-cli`)**: Command-line renderer (`taranaki-cli-rgb`, `taranaki-cli-spectral`).
- **`hypothesis/` (`hypothesis`)**: $\chi^2$ and Student's $t$-test statistical verification library.
- **`tools/`**: Python importers and builders for official Blender, Khronos glTF, Poly Haven CC0, and Stanford 3D scan showcase scenes.
- **`docs/`**: User guide and plugin reference built with `mdbook` (`mdbook serve docs --open`).

---

## Scene & Asset Credits

The gallery showcases open-source 3D assets from the computer graphics community:

| Scene(s) | Original Asset Source | License / Attribution |
| :--- | :--- | :--- |
| **BMW27 Automotive Studio** | Mike Pan via [Blender Demo Files](https://www.blender.org/download/demo-files/) | CC0 (Public Domain) |
| **Jade Dragon, Amber Lucy & Rose-Quartz Buddha** | [Stanford 3D Scanning Repository](https://graphics.stanford.edu/data/3Dscanrep/) via [`common-3d-test-models`](https://github.com/alecjacobson/common-3d-test-models) | Stanford Computer Graphics Laboratory (research / non-commercial) |
| **Prehistoric Mosquito in Baltic Amber** | Loïc Norgeot via [Khronos glTF Sample Assets](https://github.com/KhronosGroup/glTF-Sample-Assets) | CC-BY 4.0 |
| **Sponza Palace Atrium** | [Khronos glTF Sample Assets](https://github.com/KhronosGroup/glTF-Sample-Assets) (originally Marko Dabrović & Frank Meinl) | CC-BY 4.0 |
| **Architectural Interiors (Office, Gothic Hall, Chinese Salon, Patisserie, Workshop)** | [Poly Haven](https://polyhaven.com/) models, textures & studio HDRIs | CC0 (Public Domain) |

---

## License

Taranaki is licensed under the **[MIT License](LICENSE)**.

## Author

Created by Philippe Weier. Feel free to open an issue, suggestion, or question!
