# Samplers (`[sampler]`)

Samplers generate the pseudo-random numbers in \\([0, 1)\\) consumed by sensors, integrators, BSDFs, emitters, and participating media during Monte Carlo integration.

---

## Independent Sampler (`independent`) <span class="plugin-badge">type = "independent"</span> {#independent}

Generates statistically independent uniform pseudo-random numbers \\(u \sim \mathcal{U}[0, 1)\\) using a fast, per-block seeded **PCG32 (`Pcg32`)** generator.

To ensure deterministic reproducibility across multithreaded runs, each \\(32 \times 32\\) film block clones the base `Sampler` and re-seeds it deterministically from the block's unique tile index.

### Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `seed` | `u64` | `0` | Base random number generator seed |
| `samples_per_pixel` | `usize` | `128` | Total number of Monte Carlo samples accumulated per pixel (spp) |
| `samples_per_progression` | `usize` | `32` | Number of samples rendered per progressive viewport update pass |

### `.tnki` Example

```toml
[sampler]
type = "independent"
seed = 0
samples_per_pixel = 1024
samples_per_progression = 32
```

---

## Primary Sample Space MLT Sampler (`PssmltSampler`) {#pssmlt-sampler}

Used internally by the [`pssmlt`](integrators.md#pssmlt) integrator. Maintains a lazy vector of primary sample space coordinates \\(\mathbf{u} \in [0, 1)^D\\) along with backup copies for Markov-chain reject steps, mutating coordinates via Kelemen small steps (\\(\mathcal{N}(0, \sigma^2)\\) via clamped `erf_inv`, wrapped periodically with `rem_euclid(1.0)`) or independent large steps.
