# Getting Started & Compilation

## Prerequisites

- **Rust Toolchain**: Rust stable (`1.75+`) via [rustup](https://rustup.rs/).
- **Platform Dependencies**:
  - **Windows / macOS**: No extra system packages are required.
  - **Linux (Ubuntu / Debian)**: Install the windowing and GTK3 development headers required by `winit`, `glutin`, and `rfd` (native file dialogs):
    ```bash
    sudo apt install libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev \
      libxcb-xfixes0-dev libspeechd-dev libxkbcommon-dev libssl-dev
    ```

---

## Cargo Aliases (Recommended)

Taranaki defines convenient Cargo aliases in `.cargo/config.toml` at the workspace root so you can build, launch, and test both **RGB** and **Spectral** variants with a single command:

| Command | Target Binary | Variant Features | Description |
| :--- | :--- | :--- | :--- |
| `cargo gui-rgb` | `taranaki-rgb` | `rgb`, `gui` | Launch the interactive desktop GUI in RGB mode |
| `cargo gui-spectral` | `taranaki-spectral` | `spectral`, `gui` | Launch the interactive desktop GUI in Hero-Wavelength Spectral mode |
| `cargo cli-rgb` | `taranaki-cli-rgb` | `rgb` | Run the command-line batch renderer in RGB mode |
| `cargo cli-spectral` | `taranaki-cli-spectral` | `spectral` | Run the command-line batch renderer in Hero-Wavelength Spectral mode |
| `cargo test-rgb` | Workspace tests | `rgb` | Run unit, BSDF \\(\chi^2\\), direct-light \\(t\\)-test, and furnace tests in RGB mode |
| `cargo test-spectral` | Workspace tests | `spectral` | Run unit, BSDF \\(\chi^2\\), direct-light \\(t\\)-test, and furnace tests in Spectral mode |

---

## Command-Line Interface (`taranaki-cli`)

Both `taranaki-cli-rgb` and `taranaki-cli-spectral` accept a `.tnki` scene file path and optional flags:

```bash
# Render a scene in RGB mode and save to PNG or OpenEXR
cargo cli-rgb data/scenes/cbox/cbox.tnki -o cbox.png
cargo cli-rgb data/scenes/multilayered/multilayered_fast_ibl.tnki -o multilayered.exr

# Render a dispersive or iridescent scene in Spectral mode
cargo cli-spectral data/scenes/prism/prism.tnki -o prism.png
cargo cli-spectral data/scenes/iridescence/final_pearl.tnki -o pearl.png
```

### CLI Options

| Flag / Option | Short | Default | Description |
| :--- | :--- | :--- | :--- |
| `<INPUT>` | *(pos)* | *Required* | Path to the input `.tnki` scene configuration file |
| `--output <FILE>` | `-o` | `<scene_name>.exr` | Output image path. Supported extensions: `.exr`, `.png`, `.jpg`/`.jpeg`, `.hdr` |
| `--threads <N>` | `-t` | All logical CPUs | Number of worker threads in the Rayon thread pool |

---

## Interactive Desktop GUI (`taranaki-gui`)

You can launch the GUI either with an empty workspace (and open scenes via `File -> Open Scene`) or by passing a `.tnki` scene directly on the command line:

```bash
# Launch empty GUI
cargo gui-rgb

# Launch Spectral GUI with the dispersive prism scene pre-loaded
cargo gui-spectral data/scenes/prism/prism.tnki
```

---

## Combining Feature Flags Manually

To enable **64-bit double precision (`double_precision`)** alongside `rgb` or `spectral`, invoke `cargo run` or `cargo build` directly:

```bash
# GUI + RGB + Double Precision (f64)
cargo run -p taranaki-gui --release --bin taranaki-rgb --features="rgb double_precision"

# CLI + Spectral + Double Precision (f64)
cargo run -p taranaki-cli --release --bin taranaki-cli-spectral --features="spectral double_precision"
```
