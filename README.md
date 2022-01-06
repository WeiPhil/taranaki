# Taranaki : A Physically-Based renderer in Rust

TODO

## Documentation

TODO

## Packages Overview

Taranaki is composed of three packages, a core library `taranaki-core` that provides all the rendering functionalities as a library, and two packages providing either a command-line interface `taranaki-cli` or a graphical user interface with added functionalities `taranaki-gui`. 
The renderer also offers different operating modes, a *spectral* mode that can render wavelength-dependent effects such as light dispersion as well as a classical tri-stimulus *rgb* renderer. If desired, the renderer can also be set to use *double-precision* for precision-sensitive applications instead of the default single-precision floating point operations. The modes can be set as features in the core library `taranaki-core`.

## Compilation

To compile Taranaki you need to choose a backend (either cli or gui) and the desired modes/features you want to enable, e.g.:

```bash
# All the commands needs to be run from the root directory
#
# gui + rgb
cargo run -p taranaki-gui --release --bin taranaki-rgb --features="rgb"
# gui + spectral
cargo run -p taranaki-gui --release --bin taranaki-spectral --features="spectral"
# gui + rgb + double precision
cargo run -p taranaki-gui --release --bin taranaki-rgb --features="rgb" --features="double_precision"
# cli + rgb
cargo run -p taranaki-cli --release --bin taranaki-cli-rgb --features="rgb"
# cli + spectral
cargo run -p taranaki-cli --release --bin taranaki-cli-spectral --features="spectral"
# cli + spectral + double precision
cargo run -p taranaki-cli --release --bin taranaki-cli-spectral --features="spectral" --features="double_precision"
```

On linux you will also need to install the following packages to compile the GUI successfully:

```bash
sudo apt install libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libspeechd-dev libxkbcommon-dev libssl-dev
```

## About

This project was created by Philippe Weier. 
Don't hesitate to post any issue, suggestion or question.




