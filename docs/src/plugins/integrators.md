# Integrators (`[integrator]`)

Integrators implement the light transport algorithm that estimates incident radiance at the sensor film. In `.tnki` files, the integrator is configured in the top-level `[integrator]` table.

### Overview of Available Integrators

| Plugin `type` | Class | Description |
| :--- | :--- | :--- |
| [`path`](#path) | `PathIntegrator` | Unidirectional path tracer with Multiple Importance Sampling (MIS) & Russian Roulette |
| [`pathvol`](#pathvol) | `PathVolIntegrator` | Volumetric path tracer supporting homogeneous participating media and subsurface scattering |
| [`pssmlt`](#pssmlt) | `PssmltIntegrator` | Kelemen Primary Sample Space Metropolis Light Transport (MCMC) |
| [`pathnee`](#pathnee) | `PathNeeIntegrator` | Next-Event-Estimation-only unidirectional path tracer |
| [`pathbsdf`](#pathbsdf) | `PathBsdfIntegrator` | BSDF-importance-sampling-only unidirectional path tracer |
| [`ao`](#ao) | `AoIntegrator` | Ambient occlusion diagnostic integrator |
| [`normals`](#normals) | `NormalsIntegrator` | Shading normal diagnostic integrator |

---

## Path Tracer (`path`) <span class="plugin-badge">type = "path"</span> {#path}

Unidirectional Monte Carlo path tracer that combines **Next Event Estimation (emitter sampling)** and **BSDF importance sampling** at every bounce using the **Power Heuristic** (\\(\beta = 2\\)) for Multiple Importance Sampling (MIS). In `spectral` mode, it additionally tracks wavelength-dependent path probabilities via `SpectralPdfAccumulator` for Hero-Wavelength MIS.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `max_depth` | `Int` | `-1` | Maximum number of path bounces (`-1` = unbounded, terminated only by Russian Roulette) |
| `rr_start_depth` | `Int` | `5` | Bounce depth at which Russian Roulette path termination begins (`-1` = disabled) |
| `envmap_visible` | `bool` | `true` | Whether primary camera rays (`depth == 1`) directly see the environment map |
| `enable_aovs` | `bool` | `false` | When `true`, outputs a 3-channel shading `normal` AOV alongside the beauty render |

### `.tnki` Example

```toml
[integrator]
type = "path"
max_depth = 12
rr_start_depth = 5
envmap_visible = true
enable_aovs = false
```

---

## Volumetric Path Tracer (`pathvol`) <span class="plugin-badge">type = "pathvol"</span> {#pathvol}

<div align="center">
  <img src="../assets/gallery/subsurface_jade.png" alt="Volumetric Path Tracer Subsurface Scattering" width="85%" />
</div>

Extends `path` to account for absorption, out-scattering, and in-scattering inside [participating media](media_phases.md) (`homogeneous`). Tracks active media across refractive/null surface boundaries and combines free-flight distance sampling with surface/medium MIS.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `max_depth` | `Int` | `-1` | Maximum surface + volume scattering bounces (`-1` = unbounded) |
| `rr_start_depth` | `Int` | `5` | Bounce depth at which Russian Roulette begins |
| `envmap_visible` | `bool` | `true` | Whether primary camera rays directly see the environment map |
| `scene_medium` | `Option<MediumConfig>` | `None` | Optional global ambient medium filling the exterior scene volume |

### `.tnki` Example

```toml
[integrator]
type = "pathvol"
max_depth = 64
rr_start_depth = 10
envmap_visible = false
```

---

## Primary Sample Space Metropolis Light Transport (`pssmlt`) <span class="plugin-badge">type = "pssmlt"</span> {#pssmlt}

<div align="center">
  <img src="../assets/gallery/cbox_pssmlt.png" alt="Primary Sample Space MLT" width="60%" />
</div>

Implements [Kelemen et al. (2002) *"A Simple and Robust Mutation Strategy for the Metropolis Light Transport Algorithm"*](https://sirkan.iit.bme.hu/~szirmay/metro_simple.pdf). Operates in primary sample space \\([0, 1)^D\\) using a lazy Markov-chain sampler (`PssmltSampler`) that alternates between:
- **Large steps** (with probability `large_step_probability`), which draw an independent uniform sample across \\([0, 1)^D\\) to ensure ergodicity and global exploration, and
- **Small steps**, which perturb existing coordinates using a Gaussian step of standard deviation `sigma` wrapped periodically onto \\([0, 1)\\) via `rem_euclid(1.0)`.

Before running `parallel_chains` Markov chains across the thread pool, `pssmlt` traces `luminance_samples` bootstrap paths to estimate the average image luminance \\(b\\) and initialize the chain states by importance-sampling the bootstrap luminance distribution.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `max_depth` | `Int` | `-1` | Maximum path depth passed to the underlying path evaluator |
| `luminance_samples` | `UInt` | `100000` | Number of bootstrap paths used to estimate image luminance \\(b\\) *(alias: `num_bootstrap_samples`)* |
| `parallel_chains` | `usize` | `1000` | Number of Markov chains executed in parallel *(alias: `num_chains`)* |
| `large_step_probability` | `Float` | `0.3` | Probability \\(p\_{\text{large}} \in (0, 1]\\) of proposing an independent large-step mutation |
| `sigma` | `Float` | `0.01` | Standard deviation \\(\sigma\\) of Gaussian small-step perturbations in primary sample space |
| `nested_integrator` | `SamplingIntegratorConfig` | `path` | Underlying sampling integrator evaluated by each Markov chain proposal |

### `.tnki` Example

```toml
[integrator]
type = "pssmlt"
max_depth = 8
luminance_samples = 100000
parallel_chains = 1000
large_step_probability = 0.3
sigma = 0.01
```

---

## NEE-Only (`pathnee`) & BSDF-Only (`pathbsdf`) Path Tracers {#pathnee} {#pathbsdf}

Single-strategy unidirectional path tracers used primarily for variance comparison and statistical \\(t\\)-test verification against the full MIS `path` integrator:
- **`pathnee`** <span class="plugin-badge">type = "pathnee"</span>: Accounts for direct illumination exclusively via Next Event Estimation (except at specular Dirac bounces).
- **`pathbsdf`** <span class="plugin-badge">type = "pathbsdf"</span>: Accounts for illumination exclusively when BSDF-sampled rays intersect emitters directly.

Both accept `max_depth` (`-1`), `rr_start_depth` (`5`), and `envmap_visible` (`true`).

---

## Ambient Occlusion (`ao`) & Shading Normals (`normals`) {#ao} {#normals}

Fast diagnostic integrators for previewing scene geometry and shading frames:
- **`ao`** <span class="plugin-badge">type = "ao"</span>: Casts cosine-weighted hemisphere shadow rays from the primary hit point and scales by `albedo` (default `[0.5, 0.5, 0.5]`).
- **`normals`** <span class="plugin-badge">type = "normals"</span>: Maps the world-space shading normal \\(\mathbf{n}\_s \in [-1, 1]^3\\) to \\(\frac{1}{2}(\mathbf{n}\_s + \mathbf{1}) \in [0, 1]^3\\).
