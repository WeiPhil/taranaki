<div align="center">
  <img src="assets/logo.png" alt="Taranaki Logo" width="120" height="120" />
  <h1>Taranaki</h1>
  <p><em>A Physically-Based Spectral &amp; RGB Monte Carlo Renderer in Rust</em></p>
</div>

---

Welcome to the documentation of **Taranaki**, a physically-based Monte Carlo renderer implemented in Rust. Taranaki combines compile-time rendering variants (**RGB** vs. **Hero-Wavelength Spectral**, `f32` vs. `f64`) with an interactive **egui + OpenGL** desktop GUI for live scene authoring and inspection.

---

## Feature Showcase Gallery

<div class="gallery-grid">
<table>
  <tr>
    <td colspan="2" align="center">
      <a href="plugins/bsdfs.html#principled"><img src="assets/gallery/bmw27_hero.png" alt="BMW27 — Blender Cycles Demo Scene (Mike Pan)" /></a><br />
      <strong>BMW27 — Automotive Studio (Blender Cycles Demo · 700K Triangles)</strong><br />
      <sub><a href="plugins/bsdfs.html#principled"><code>principled</code></a> clearcoat metallic paint + <a href="plugins/bsdfs.html#roughconductor"><code>roughconductor</code></a> + <a href="plugins/bsdfs.html#bumpmap"><code>bumpmap</code></a> + <a href="plugins/sensors_films.html#thinlens"><code>thinlens</code></a></sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <a href="plugins/bsdfs.html#principled"><img src="assets/gallery/sponza_atrium.png" alt="The Sponza Palace Atrium (Khronos PBR glTF)" /></a><br />
      <strong>The Sponza Palace Atrium (Khronos PBR glTF · 22 Material Groups &amp; 69 PBR Textures)</strong><br />
      <sub><a href="plugins/bsdfs.html#principled"><code>principled</code></a> + <a href="plugins/bsdfs.html#normalmap"><code>normalmap</code></a> + <a href="plugins/emitters.html#collimated"><code>collimated</code></a> + <a href="plugins/shapes_accel.html#bvh"><code>bvh</code></a></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <a href="plugins/media_phases.html#homogeneous"><img src="assets/gallery/subsurface_jade.png" alt="Volumetric Subsurface Scattering (Jade, Amber & Rose Quartz)" /></a><br />
      <strong>Volumetric Subsurface Scattering (Imperial Jade, Honey Amber &amp; Rose Quartz)</strong><br />
      <sub><a href="plugins/integrators.html#pathvol"><code>pathvol</code></a> + <a href="plugins/media_phases.html#homogeneous"><code>homogeneous</code></a> + <a href="plugins/media_phases.html#hg"><code>hg</code></a> + <a href="plugins/bsdfs.html#roughdielectric"><code>roughdielectric</code></a></sub>
    </td>
    <td width="50%" align="center">
      <a href="plugins/media_phases.html#homogeneous"><img src="assets/gallery/mosquito_amber.png" alt="Prehistoric Mosquito in Volumetric Baltic Amber" /></a><br />
      <strong>Prehistoric Mosquito in Volumetric Baltic Amber (Khronos CC-BY)</strong><br />
      <sub><a href="plugins/integrators.html#pathvol"><code>pathvol</code></a> + <a href="plugins/media_phases.html#homogeneous"><code>homogeneous</code></a> + <a href="plugins/bsdfs.html#normalmap"><code>normalmap</code></a> + <a href="plugins/sensors_films.html#thinlens"><code>thinlens</code></a></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <a href="plugins/bsdfs.html#roughplastic"><img src="assets/gallery/bitterli_kitchen.png" alt="Country Kitchen (Jay-Artist / Benedikt Bitterli)" /></a><br />
      <strong>Country Kitchen (Jay-Artist / Bitterli CC0)</strong><br />
      <sub><a href="plugins/bsdfs.html#roughplastic"><code>roughplastic</code></a> + <a href="plugins/bsdfs.html#roughconductor"><code>roughconductor</code></a> + <a href="plugins/bsdfs.html#dielectric"><code>dielectric</code></a> + <a href="plugins/shapes_accel.html#bvh"><code>bvh</code></a></sub>
    </td>
    <td width="50%" align="center">
      <a href="plugins/emitters.html#environment"><img src="assets/gallery/bitterli_classroom.png" alt="Sunlit Japanese Classroom (NovaZeeke / Benedikt Bitterli)" /></a><br />
      <strong>Sunlit Japanese Classroom (NovaZeeke / Bitterli CC0)</strong><br />
      <sub><a href="plugins/bsdfs.html#roughplastic"><code>roughplastic</code></a> + <a href="plugins/bsdfs.html#roughconductor"><code>roughconductor</code></a> + <a href="plugins/emitters.html#collimated"><code>collimated</code></a> + <a href="plugins/emitters.html#environment"><code>environment</code></a></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <a href="plugins/bsdfs.html#roughplastic"><img src="assets/gallery/bitterli_living_room.png" alt="Victorian Bay-Window Living Room (Wig42 / Benedikt Bitterli)" /></a><br />
      <strong>Victorian Bay-Window Living Room (Wig42 / Bitterli CC-BY)</strong><br />
      <sub><a href="plugins/bsdfs.html#roughplastic"><code>roughplastic</code></a> + <a href="plugins/bsdfs.html#roughconductor"><code>roughconductor</code></a> + <a href="plugins/bsdfs.html#dielectric"><code>dielectric</code></a> + <a href="plugins/shapes_accel.html#bvh"><code>bvh</code></a></sub>
    </td>
    <td width="50%" align="center">
      <a href="plugins/bsdfs.html#principled"><img src="assets/gallery/polyhaven_office.png" alt="Architect & Collector's Office (Poly Haven CC0)" /></a><br />
      <strong>Architect &amp; Collector's Office (22+ Poly Haven CC0 Models)</strong><br />
      <sub><a href="plugins/bsdfs.html#principled"><code>principled</code></a> + <a href="plugins/bsdfs.html#normalmap"><code>normalmap</code></a> + <a href="plugins/bsdfs.html#dielectric"><code>dielectric</code></a> + <a href="plugins/sensors_films.html#thinlens"><code>thinlens</code></a> + <a href="plugins/shapes_accel.html#bvh"><code>bvh</code></a></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <a href="plugins/bsdfs.html#principled"><img src="assets/gallery/polyhaven_chinese_salon.png" alt="Imperial Chinese Tea Salon & Scholar's Pavilion" /></a><br />
      <strong>Imperial Chinese Tea Salon &amp; Scholar's Pavilion (20+ Poly Haven CC0 Models)</strong><br />
      <sub><a href="plugins/bsdfs.html#principled"><code>principled</code></a> + <a href="plugins/bsdfs.html#normalmap"><code>normalmap</code></a> + <a href="plugins/sensors_films.html#thinlens"><code>thinlens</code></a> + <a href="plugins/shapes_accel.html#bvh"><code>bvh</code></a></sub>
    </td>
    <td width="50%" align="center">
      <a href="plugins/bsdfs.html#principled"><img src="assets/gallery/polyhaven_gothic_hall.png" alt="Gothic Alchemist's Banquet & Armory Hall" /></a><br />
      <strong>Gothic Alchemist's Banquet &amp; Armory Hall (20+ Poly Haven CC0 Models)</strong><br />
      <sub><a href="plugins/bsdfs.html#principled"><code>principled</code></a> + <a href="plugins/bsdfs.html#dielectric"><code>dielectric</code></a> + <a href="plugins/sensors_films.html#thinlens"><code>thinlens</code></a> + <a href="plugins/shapes_accel.html#bvh"><code>bvh</code></a></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <a href="plugins/bsdfs.html#principled"><img src="assets/gallery/polyhaven_workshop.png" alt="Inventor's & Chemist's Industrial Workshop" /></a><br />
      <strong>Inventor's &amp; Chemist's Industrial Workshop (22+ Poly Haven CC0 Models)</strong><br />
      <sub><a href="plugins/bsdfs.html#principled"><code>principled</code></a> + <a href="plugins/bsdfs.html#dielectric"><code>dielectric</code></a> + <a href="plugins/sensors_films.html#thinlens"><code>thinlens</code></a> + <a href="plugins/shapes_accel.html#bvh"><code>bvh</code></a></sub>
    </td>
    <td width="50%" align="center">
      <a href="plugins/bsdfs.html#principled"><img src="assets/gallery/polyhaven_bakery.png" alt="Sunlit Botanical Patisserie & Artisanal Cafe" /></a><br />
      <strong>Sunlit Botanical Patisserie &amp; Artisanal Cafe (22+ Poly Haven CC0 Models)</strong><br />
      <sub><a href="plugins/bsdfs.html#principled"><code>principled</code></a> + <a href="plugins/bsdfs.html#normalmap"><code>normalmap</code></a> + <a href="plugins/sensors_films.html#thinlens"><code>thinlens</code></a> + <a href="plugins/shapes_accel.html#bvh"><code>bvh</code></a></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <a href="plugins/bsdfs.html#roughplastic"><img src="assets/gallery/bitterli_staircase.png" alt="The Wooden Staircase (Wig42 / Benedikt Bitterli)" style="max-height: 400px; width: auto;" /></a><br />
      <strong>The Wooden Staircase (Wig42 / Bitterli CC-BY)</strong><br />
      <sub><a href="plugins/bsdfs.html#roughplastic"><code>roughplastic</code></a> + <a href="plugins/bsdfs.html#roughconductor"><code>roughconductor</code></a> + <a href="plugins/bsdfs.html#dielectric"><code>dielectric</code></a> + <a href="plugins/shapes_accel.html#bvh"><code>bvh</code></a></sub>
    </td>
    <td width="50%" align="center">
      <a href="plugins/bsdfs.html#conductor"><img src="assets/gallery/bitterli_bathroom.png" alt="Contemporary Bathroom / Salle de Bain (Nacho / Benedikt Bitterli)" style="max-height: 400px; width: auto;" /></a><br />
      <strong>Contemporary Bathroom / Salle de Bain (Nacho / Bitterli CC-BY)</strong><br />
      <sub><a href="plugins/bsdfs.html#conductor"><code>conductor</code></a> + <a href="plugins/bsdfs.html#roughplastic"><code>roughplastic</code></a> + <a href="plugins/bsdfs.html#dielectric"><code>dielectric</code></a> + <a href="plugins/shapes_accel.html#bvh"><code>bvh</code></a></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <a href="plugins/bsdfs.html#roughiridescentconductor"><img src="assets/gallery/iridescent_bot.png" alt="Spectral Thin-Film Iridescence" /></a><br />
      <strong>Hero-Wavelength Airy Thin-Film Iridescence</strong><br />
      <sub><a href="plugins/bsdfs.html#roughiridescentconductor"><code>roughiridescentconductor</code></a> (\(d = 505\text{ nm}\), \(\eta = 1.39\))</sub>
    </td>
    <td width="50%" align="center">
      <a href="plugins/bsdfs.html#sellmeier"><img src="assets/gallery/prism_sellmeier.png" alt="Dispersive Sellmeier Prism" /></a><br />
      <strong>Sellmeier Dispersion &amp; SAH BVH</strong><br />
      <sub><a href="plugins/bsdfs.html#sellmeier"><code>sellmeier</code></a> + <a href="plugins/shapes_accel.html#bvh"><code>bvh</code></a> + <a href="plugins/emitters.html#collimated"><code>collimated</code></a></sub>
    </td>
  </tr>
</table>
</div>

---

## Compile-Time Rendering Modes

Taranaki selects its color representation and floating-point precision at compile time via Cargo feature flags:

| Feature Flag | Spectrum Representation | Wavelengths / Channels | Typical Use Case |
| :--- | :--- | :--- | :--- |
| **`rgb`** *(default)* | Tristimulus sRGB (`GenericSpectrum<Float, 3>`) | 3 channels (`R`, `G`, `B`) | Fast general-purpose rendering, layered materials, volumetric scattering |
| **`spectral`** | Hero-Wavelength Spectral (`GenericSpectrum<Float, 4>`) | 4 stratified wavelengths \\(\lambda\_i \in [360, 830]\text{ nm}\\) per ray | Sellmeier dispersion (`sellmeier`), Airy & transfer-matrix thin-film iridescence (`*iridescent*`) |
| **`double_precision`** | 64-bit IEEE-754 floating point (`f64`) | Combinable with `rgb` or `spectral` | High-precision numerical verification |
| **`gui`** | Enables `egui` live inspector (`ConfigurableUi`) | Combinable with all modes | Interactive desktop GUI (`taranaki-rgb`, `taranaki-spectral`) |

---

## Documentation Map

- **User & Developer Guide**:
  - **[Getting Started & Compilation](getting_started.md)**: Building and running the CLI and GUI binaries, Cargo aliases, and system dependencies.
  - **[Interactive GUI Guide](gui_guide.md)**: Navigating the 3D viewport, 6-DoF flycam, tone mapping, AOV inspection, and live scene editing.
  - **[Scene Format (`.tnki`)](scene_format.md)**: Complete guide to the `.tnki` TOML scene language, transform chains, spectral uplifting, and instancing.
  - **[Architecture & Statistical Testing](architecture.md)**: Deep dive into Hero-Wavelength MIS and \\(\chi^2\\) / Student's \\(t\\) statistical verification.
- **Plugin Reference**:
  - **[BSDFs](plugins/bsdfs.md)** · **[Integrators](plugins/integrators.md)** · **[Shapes & Acceleration](plugins/shapes_accel.md)** · **[Emitters](plugins/emitters.md)** · **[Sensors, Films & Filters](plugins/sensors_films.md)** · **[Textures & Measured Spectra](plugins/textures_spectra.md)** · **[Media & Phase Functions](plugins/media_phases.md)** · **[Samplers](plugins/samplers.md)**
