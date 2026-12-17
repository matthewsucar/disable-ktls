# disable-ktls

This program refuses permission for the setsockopt() call required to use kTLS. It attaches to a cgroupv2, probably the root cgroupv2 in order to globally mitigate the security issue for which it was designed. If you cgroupv2 is not mounted at /sys/fs/cgroup you'll need to pass the path to the root of the cgroupv2 hierarchy. On SLES you probably need this:

disable-ktls -c /sys/fs/cgroup/unified

If you get an error about "bpf_link_create"

If you don't have a rust toolchain, you can most likely build this as follows:

```

module purge --force
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup install stable
rustup toolchain install nightly --component rust-src
cargo install binstall
cargo binstall bpf-linker
git clone https://github.com/matthewsucar/disable-ktls.git
cd disable-ktls
cargo build

```

A sample systemd unit file is provided. I installed this as follows:

```
cp target/debug/disable-ktls /opt/ncar/sbin/
cp disable-ktls.service /etc/systemd/system/
systemctl start disable-ktls
systemctl enable disable-ktls

```

You might want to install it elsewhere and will need to edit the unit file accordingly (potentially also to pass the location of your cgroupv2 mount)

The rest of this document is the default README provided by https://github.com/aya-rs/aya-template (cargo generate). Included here in case it also helps anyone....



## Prerequisites

1. stable rust toolchains: `rustup toolchain install stable`
1. nightly rust toolchains: `rustup toolchain install nightly --component rust-src`
1. (if cross-compiling) rustup target: `rustup target add ${ARCH}-unknown-linux-musl`
1. (if cross-compiling) LLVM: (e.g.) `brew install llvm` (on macOS)
1. bpf-linker: `cargo install bpf-linker` (`--no-default-features` on macOS)

## Build & Run

Use `cargo build`, `cargo check`, etc. as normal. Run your program with:

```shell
cargo run --release
```

Cargo build scripts are used to automatically build the eBPF correctly and include it in the
program.

## Cross-compiling on macOS

Cross compilation should work on both Intel and Apple Silicon Macs.

```shell
cargo build --package disable-ktls --release \
  --target=${ARCH}-unknown-linux-musl \
  --config=target.${ARCH}-unknown-linux-musl.linker=\"rust-lld\"
```
The cross-compiled program `target/${ARCH}-unknown-linux-musl/release/disable-ktls` can be
copied to a Linux server or VM and run there.

## License

With the exception of eBPF code, disable-ktls is distributed under the terms
of either the [MIT license] or the [Apache License] (version 2.0), at your
option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this crate by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.

### eBPF

All eBPF code is distributed under either the terms of the
[GNU General Public License, Version 2] or the [MIT license], at your
option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this project by you, as defined in the GPL-2 license, shall be
dual licensed as above, without any additional terms or conditions.

[Apache license]: LICENSE-APACHE
[MIT license]: LICENSE-MIT
[GNU General Public License, Version 2]: LICENSE-GPL2
