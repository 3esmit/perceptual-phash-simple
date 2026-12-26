# perceptual-phash-simple

Rust implementation of ImageHash simple pHash using a horizontal DCT.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-phash-simple.git perceptual-phash-simple
```

```rust
use perceptual_phash_simple::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_phash_simple::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

Only the first eight rows of the 32×32 grayscale thumbnail contribute. Frequencies 1 through 8 from each row share a single mean threshold.

The 32-point transform follows SciPy 1.17.0 pocketfft in pure Rust. The mean follows the eight-accumulator reduction in NumPy 2.3.5. See [pocketfft license](POCKETFFT-LICENSE). Tested against ImageHash 4.3.2 and 5.0.3 with Pillow 13.0.0.

## Implementation notes

ImageHash transforms the entire thumbnail and then selects a slice. Rust skips 24 row transforms and computes only the first nine outputs for each remaining row, discarding the constant term. Pairing the partial sums in NumPy’s order keeps the threshold reproducible when opposite brightness changes almost cancel.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 5 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and ImageHash 4.3.2

All 5 outputs matched. Rust had a lower median in 5 of 5 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 21.32 | 22.22 | 23.13 | 108.5 | 426.9 | 4.885× | 45,011 |
| 512×512 noise | 755.0 | 868.3 | 1119.9 | 2057.7 | 4464.5 | 2.370× | 1151.6 |
| 512×512 pattern | 755.0 | 810.7 | 1166.1 | 5278.2 | 11,013 | 6.510× | 1233.4 |
| 640×480 noise | 866.0 | 947.1 | 1169.7 | 2620.3 | 5742.2 | 2.767× | 1055.9 |
| 1024×1024 noise | 2970.3 | 3474.8 | 4763.9 | 9652.1 | 12,617 | 2.778× | 287.8 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 26.51 | 190.4 | 2.05 | 47.23 | 1.32 | 7.20 |
| 512×512 noise | 891.6 | 2409.7 | 3.07 | 48.64 | 2.35 | 8.50 |
| 512×512 pattern | 955.9 | 5738.9 | 3.01 | 48.96 | 2.28 | 8.50 |
| 640×480 noise | 1266.5 | 3280.9 | 3.13 | 49.23 | 2.40 | 8.55 |
| 1024×1024 noise | 4251.9 | 9965.3 | 6.14 | 55.08 | 5.41 | 12.24 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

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

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/JohannesBuchner/imagehash>
- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-phash-simple/blob/c997e353aabc63e2427de1e3e96481e19a981d60/LICENSE).
