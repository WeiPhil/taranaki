# Taranaki : A Physically-Based renderer in Rust

TODO

## Documentation

TODO

## Packages Overview

Taranaki is composed of three packages, a core library `taranaki-core` that provides all the rendering functionalities as a library, and two packages providing either a command-line interface `taranaki-cli` or a graphical user interface with added functionalities `taranaki-gui`. 
The renderer also offers different operating modes, a *spectral* mode that can render wavelength-dependent effects such as light dispersion as well as a classical tri-stimulus *rgb* renderer. If desired the renderer can also be set to use *double-precision* instead of the default single-precision floating point operations for precision-sensitive applications. The modes can be set as features in the core library `taranaki-core`.

## Compilation

To compile Taranaki you need to choose a backend (either cli or gui) and the desired modes/features you want to enable, e.g.:

```bash
# All the commands needs to be run from the root directory
#
# gui + rgb
cargo build -p taranaki-gui --release --bin taranaki-gui-spectral --features="rgb"
# gui + spectral
cargo build -p taranaki-gui --release --bin taranaki-gui-spectral --features="spectral"
# gui + rgb + double precision
cargo build -p taranaki-gui --release --bin taranaki-gui-spectral --features="spectral" --features="double_precision"
# cli + rgb
cargo build -p taranaki-cli --release --bin taranaki-cli-spectral --features="rgb"
# cli + spectral
cargo build -p taranaki-cli --release --bin taranaki-cli-spectral --features="spectral"
# cli + rgb + double precision
cargo build -p taranaki-cli --release --bin taranaki-cli-spectral --features="spectral" --features="double_precision"
```

To directly run the executable after a successful build you can of course also use the `cargo run` instead of `cargo build`.

## About

This project was created by Philippe Weier. 
Don't hesitate to post any issue, suggestion or question.




