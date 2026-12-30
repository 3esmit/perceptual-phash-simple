# phash-simple

Version 0.1.0

Rust implementation of ImageHash simple pHash using a horizontal DCT.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| ImageHash 4.3.2 | **64.00%** | 2.37×–6.51× | 5/5 | 5/5 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-phash-simple.git --branch main phash-simple
```

```rust
use phash_simple::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = phash_simple::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

Only the first eight rows of the 32×32 grayscale thumbnail contribute. Frequencies 1 through 8 from each row share a single mean threshold.

The 32-point transform follows SciPy 1.17.0 pocketfft in pure Rust. The mean follows the eight-accumulator reduction in NumPy 2.3.5. See [pocketfft license](POCKETFFT-LICENSE).

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. ImageHash 4.3.2

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **79.53% less** | 4.88× | 22.217 | 108.529 |
| 512×512 noise | **57.80% less** | 2.37× | 868.324 | 2,057.667 |
| 512×512 pattern | **84.64% less** | 6.51× | 810.745 | 5,278.198 |
| 640×480 noise | **63.85% less** | 2.77× | 947.101 | 2,620.279 |
| 1024×1024 noise | **64.00% less** | 2.78× | 3,474.752 | 9,652.12 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 23.13 | 426.9 | 45,011 |
| 512×512 noise | 1119.9 | 4464.5 | 1151.6 |
| 512×512 pattern | 1166.1 | 11,013 | 1233.4 |
| 640×480 noise | 1169.7 | 5742.2 | 1055.9 |
| 1024×1024 noise | 4763.9 | 12,617 | 287.8 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 26.51 | 190.4 | 2.05 | 47.23 | 1.32 | 7.20 |
| 512×512 noise | 891.6 | 2409.7 | 3.07 | 48.64 | 2.35 | 8.50 |
| 512×512 pattern | 955.9 | 5738.9 | 3.01 | 48.96 | 2.28 | 8.50 |
| 640×480 noise | 1266.5 | 3280.9 | 3.13 | 49.23 | 2.40 | 8.55 |
| 1024×1024 noise | 4251.9 | 9965.3 | 6.14 | 55.08 | 5.41 | 12.24 |

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 9,920 | 7,296 | 7 / 0 | 7,344 | 40 |
| 512×512 noise | 786,432 | 292,552 | 279,680 | 7 / 0 | 279,728 | 40 |
| 512×512 pattern | 786,432 | 292,552 | 279,680 | 7 / 0 | 279,728 | 40 |
| 640×480 noise | 921,600 | 352,364 | 323,712 | 7 / 0 | 323,760 | 40 |
| 1024×1024 noise | 3,145,728 | 1,107,080 | 1,082,496 | 7 / 0 | 1,082,544 | 40 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 162.3 | 527.5 | 26.51 | 0 | 100.01% | 2250 | 0 | 0 |
| 512×512 noise | 3912.0 | 863.7 | 891.6 | 0 | 100.01% | 57 | 0 | 0 |
| 512×512 pattern | 1119.4 | 925.1 | 955.9 | 0 | 97.92% | 61 | 0 | 6 |
| 640×480 noise | 1334.3 | 928.0 | 1255.5 | 11.00 | 100.01% | 52 | 0 | 0 |
| 1024×1024 noise | 4011.5 | 863.4 | 4223.9 | 28.00 | 100.01% | 14 | 0 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.88 | 2.05 | 1.27 | 132 | 2,624 |
| 512×512 noise | 2.68 | 3.07 | 2.30 | 132 | 12,872 |
| 512×512 pattern | 2.61 | 3.01 | 2.23 | 132 | 12,872 |
| 640×480 noise | 2.68 | 3.13 | 2.36 | 132 | 27,844 |
| 1024×1024 noise | 4.93 | 6.14 | 5.37 | 132 | 24,584 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Additional comparison with ImageHash 5.0.3 on the same inputs</summary>

Each row uses 21 warm calls. Match compares the complete output against the selected reference.

| Input | Median µs | p95 µs | CPU µs | Peak RSS MiB | Match |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 89.06 | 194.4 | 119.2 | 47.36 | yes |
| 512×512 noise | 1954.4 | 2517.3 | 2067.8 | 49.15 | yes |
| 512×512 pattern | 1652.8 | 2031.4 | 1871.9 | 49.15 | yes |
| 640×480 noise | 1871.1 | 2753.4 | 2062.4 | 49.45 | yes |
| 1024×1024 noise | 6517.7 | 7671.4 | 6585.1 | 55.23 | yes |

</details>

<details>
<summary>Measurement method</summary>

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

ImageHash transforms the entire thumbnail and then selects a slice. Rust skips 24 row transforms and computes only the first nine outputs for each remaining row, discarding the constant term. Pairing the partial sums in NumPy’s order keeps the threshold reproducible when opposite brightness changes almost cancel.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/JohannesBuchner/imagehash>
- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-phash-simple/blob/main/LICENSE).
