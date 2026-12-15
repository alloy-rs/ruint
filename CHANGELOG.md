# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- Section names: Added, Changed, Deprecated, Removed, Fixed, Security -->

## [Unreleased]

### Changed

- Optimize `rlp` `Encodable` for `Uint` of more than two limbs and at most 55 bytes by writing the header and the payload with one `put_slice` ([#697])

### Fixed

- Wrong `mul_mod` result when the product's top limbs equal the modulus's ([#681])
- Wrong `to_base_be` digits for zero and exact powers of the base without the `alloc` feature ([#683])
- `uint!` accepting a digit equal to the base, such as `10a_U64` ([#683])
- Panic in the SSZ and bincode 2 decoders for `Uint` when the input sets bits above `BITS`; they now return an error ([#684])
- `CompactUint::decode` accepting non-canonical SCALE compact encodings with a redundant mode or a zero most-significant byte ([#688])
- Panic in `FromSql` for `NUMERIC` values with weight 32767 ([#687])
- Panic or wrong value in `FromSql` for `BIT` and `VARBIT` when the payload does not match the bit length ([#687])
- Panic in `FromSql` for empty `JSONB` and for `JSON` and `JSONB` payloads of a single quote ([#687])
- rkyv `ArchivedUint` validation accepting a top limb above the type's width; the `CheckBytes` impls of `ArchivedUint` and `ArchivedBits` now require `Source` instead of `Trace` for the context's error type, which can break generic code that bounds only on `Trace` ([#689])
- rkyv conversions building a `Uint<BITS, LIMBS>` with mismatched `LIMBS` instead of failing to compile ([#689])
- `rlp` `Decodable` for `Uint` accepting leading zeros, lists and the two-byte form of single bytes below `0x80` ([#686])
- Undefined behavior when extracting a `Uint` from a non-`int` Python object with the `pyo3` feature, which now raises `TypeError` ([#690])
- Wrong `_PyLong_AsByteArray` call on Python 3.13 and later when extracting a `Uint` with the `pyo3` feature ([#690])
- Wrong `wrapping_from` result and `ValueNegative` payload for negative integers narrower than the `Uint` ([#701])
- Wrong `CompactRefUint::size_hint` for `Uint`s other than 256 bits, which made SCALE compact encoding panic for wider ones ([#702])
- Wrong `wrapping_from` result and `ValueNegative` payload for negative `BigInt`s with the `num-bigint` feature ([#704])
- Unused `const_select_unpredictable` feature error with the `nightly` feature on recent nightlies ([#709])
- `Uint::BYTES`, and the byte views and encoders sized by it, compiling for a `Uint<BITS, LIMBS>` with mismatched `LIMBS`, such as one built with `bytemuck::Zeroable::zeroed` ([#718])
- Wrong `num_integer::Integer::extended_gcd` coefficients for `Uint` with the `num-integer` feature, which did not satisfy `gcd = a ⋅ x + b ⋅ y`; they now do, modulo `2^BITS`

[#681]: https://github.com/alloy-rs/ruint/pull/681
[#683]: https://github.com/alloy-rs/ruint/pull/683
[#684]: https://github.com/alloy-rs/ruint/pull/684
[#686]: https://github.com/alloy-rs/ruint/pull/686
[#687]: https://github.com/alloy-rs/ruint/pull/687
[#688]: https://github.com/alloy-rs/ruint/pull/688
[#689]: https://github.com/alloy-rs/ruint/pull/689
[#690]: https://github.com/alloy-rs/ruint/pull/690
[#697]: https://github.com/alloy-rs/ruint/pull/697
[#701]: https://github.com/alloy-rs/ruint/pull/701
[#702]: https://github.com/alloy-rs/ruint/pull/702
[#704]: https://github.com/alloy-rs/ruint/pull/704
[#709]: https://github.com/alloy-rs/ruint/pull/709
[#718]: https://github.com/alloy-rs/ruint/pull/718

## [1.21.0] - 2026-10-20

### Added

- rand 0.10 support ([#644])

[#644]: https://github.com/alloy-rs/ruint/pull/644

### Changed

- Optimize `mul_mod` for operands with nonzero high limbs ([#647])
- Optimize `mul_mod` for a `2^BITS - 1` modulus ([#647])
- Optimize `add_mod` for operands less than twice the modulus ([#650])
- Optimize `div_rem`, `/` and `%` for numerators less than the divisor or that fit in a limb, and for power of two divisors ([#651])
- Optimize `overflowing_mul` and the operations built on it for sizes up to 384 bits ([#653])
- Optimize `widening_mul` ([#654])
- Test for `Less` first in `cmp`, so callers that only check for `Less` skip the equality test ([#657])
- Optimize `wrapping_shl`, `wrapping_shr` and `arithmetic_shr` for three to eight limbs with branchless limb selects ([#658])
- Optimize `<`, `<=`, `>`, `>=` and `inv_mod` ([#669])
- Optimize `div_rem`, `/` and `%` for one- and two-limb divisors and for single-limb quotients ([#671])
- Optimize `div_rem`, `/` and `%` with the `div` instruction on x86-64, a shorter reciprocal and a direct path for numerators one limb longer than the divisor ([#674])
- Optimize `<<` and `>>` by a `Uint`, `overflowing_shl`, `overflowing_shr` and the operations built on them for three to eight limbs ([#675])
- Optimize `pow` and the operations built on it for single-limb power of two bases ([#676])
- Optimize `inv_mod`, `gcd` and `gcd_extended` for sizes above 128 bits ([#678])

[#647]: https://github.com/alloy-rs/ruint/pull/647
[#650]: https://github.com/alloy-rs/ruint/pull/650
[#651]: https://github.com/alloy-rs/ruint/pull/651
[#653]: https://github.com/alloy-rs/ruint/pull/653
[#654]: https://github.com/alloy-rs/ruint/pull/654
[#657]: https://github.com/alloy-rs/ruint/pull/657
[#658]: https://github.com/alloy-rs/ruint/pull/658
[#669]: https://github.com/alloy-rs/ruint/pull/669
[#671]: https://github.com/alloy-rs/ruint/pull/671
[#674]: https://github.com/alloy-rs/ruint/pull/674
[#675]: https://github.com/alloy-rs/ruint/pull/675
[#676]: https://github.com/alloy-rs/ruint/pull/676
[#678]: https://github.com/alloy-rs/ruint/pull/678

### Fixed

- `div_3x2_ref` returns the correct quotient ([#666])
- Remove redundant homepage metadata to avoid Cargo manifest warnings ([#662])
- `num-traits`: `ToPrimitive::to_f32`/`to_f64` and `FromPrimitive::from_f32`/`from_f64` no longer return `None` for values outside the `u64` range ([#642])
- `f32::from(&Uint)` rounds once to 24 bits instead of through `f64`, so it is correctly rounded ([#652])
- `num-traits`: Document that `NumCast::from` returns `None` for source values at or above `2^128` and point float callers to `FromPrimitive` ([#664])
- `ark-ff`: Document that the 0.4, 0.5 and 0.6 `From<BigInt>` and `From<Fp>` impls for `Uint` panic when the value does not fit in `BITS` bits ([#665])

[#642]: https://github.com/alloy-rs/ruint/pull/642
[#652]: https://github.com/alloy-rs/ruint/pull/652
[#665]: https://github.com/alloy-rs/ruint/pull/665

[#662]: https://github.com/alloy-rs/ruint/pull/662
[#666]: https://github.com/alloy-rs/ruint/pull/666
[#664]: https://github.com/alloy-rs/ruint/pull/664

## [1.20.1] - 2026-09-07

### Added

- Implement shifts and shift assignments for all primitive integer types on every target, including `u64`/`i64` on 32-bit targets and `u128`/`i128`, without truncating oversized shift amounts ([#634])

[#634]: https://github.com/alloy-rs/ruint/pull/634

## [1.20.0] - 2026-07-30

### Changed

- Open-code `PartialEq` and `is_zero` on riscv to avoid `memcmp` libcalls ([#604])
- Run the core test suite on `wasm32-wasip1` in CI to catch 32-bit pointer-width bugs ([#609])
- Make `reverse_bits`, `most_significant_bits`, `inv_ring`, `checked_pow`, `strict_pow`, `overflowing_pow`, `pow`, `saturating_pow`, `wrapping_pow`, `from_limbs_slice`, `checked_from_limbs_slice`, `wrapping_from_limbs_slice`, `overflowing_from_limbs_slice`, `saturating_from_limbs_slice`, `from_uint`, and `checked_from_uint` `const` ([#614])

### Fixed

- Fix `overflowing_shl`/`overflowing_shr` overflow-flag false negatives, which also corrected the dependent `checked_*`/`strict_*`/`saturating_*` shifts and `byte()` ([#603])
- Fix `from_str_radix` rejecting the lowercase digits `g`–`z` in radix 64 ([#605])
- Reject non-finite `f64` in `TryFrom<f64>` and saturate `Uint`→`f64` conversions at 2^1024 for large `BITS` ([#606])
- `try_from_be_slice`/`try_from_le_slice` now return `None` instead of panicking for `BITS % 64` in `57..=63` ([#607])
- `from_str_radix` and `to_base_be` no longer hang or silently accept radix/base 0 or 1 ([#608])
- `checked_log`, `checked_log2`, and `checked_log10` no longer panic for small bit-widths where the base constant does not fit the type ([#610])
- Fix incorrect doc comments and formulas in the `add`, `mul`, and `gcd` algorithms ([#611])
- Mark `addmul_nx1`/`submul_nx1` `unsafe` and close soundness / safety-contract gaps in the unstable `algorithms` module ([#612])

[#603]: https://github.com/alloy-rs/ruint/pull/603
[#604]: https://github.com/alloy-rs/ruint/pull/604
[#605]: https://github.com/alloy-rs/ruint/pull/605
[#606]: https://github.com/alloy-rs/ruint/pull/606
[#607]: https://github.com/alloy-rs/ruint/pull/607
[#608]: https://github.com/alloy-rs/ruint/pull/608
[#609]: https://github.com/alloy-rs/ruint/pull/609
[#610]: https://github.com/alloy-rs/ruint/pull/610
[#611]: https://github.com/alloy-rs/ruint/pull/611
[#612]: https://github.com/alloy-rs/ruint/pull/612
[#614]: https://github.com/alloy-rs/ruint/pull/614

## [1.19.0] - 2026-07-03

### Added

- `strict_*` arithmetic operations ([#595])
- `ark-ff-06` feature flag for conversion to `ark-ff@0.6` types ([#584])

### Changed

- Made `from_str_radix` `const` ([#591])
- Made multiplication functions `const` ([#590])
- Optimize `Ord::cmp` by comparing via subtraction ([#579])
- Optimize bit count helpers (leading/trailing zeros, count ones) ([#578])
- Optimize shift implementations ([#574])

### Fixed

- Fix `to_be_bytes` on big-endian platforms ([#576])

[#595]: https://github.com/alloy-rs/ruint/pull/595
[#591]: https://github.com/alloy-rs/ruint/pull/591
[#590]: https://github.com/alloy-rs/ruint/pull/590
[#584]: https://github.com/alloy-rs/ruint/pull/584
[#579]: https://github.com/alloy-rs/ruint/pull/579
[#578]: https://github.com/alloy-rs/ruint/pull/578
[#576]: https://github.com/alloy-rs/ruint/pull/576
[#574]: https://github.com/alloy-rs/ruint/pull/574

## [1.18.0] - 2026-04-22

### Changed

- Optimize `from_str_radix` ([#557])
- Specialize `Ord::cmp`, `const_eq`, `const_is_zero` for small sizes ([#561])
- Use bit shifts for power-of-two formatting (binary, octal, hex) instead of division ([#565])
- Optimize `to_be_bytes` for full-limb sizes via per-limb `swap_bytes` ([#569])
- Extract last iteration on mul loop to reduce register pressure ([#566])

### Fixed

- Use `rkyv::primitive::ArchivedU64` ([#556])

[#556]: https://github.com/alloy-rs/ruint/pull/556
[#557]: https://github.com/alloy-rs/ruint/pull/557
[#561]: https://github.com/alloy-rs/ruint/pull/561
[#565]: https://github.com/alloy-rs/ruint/pull/565
[#566]: https://github.com/alloy-rs/ruint/pull/566
[#569]: https://github.com/alloy-rs/ruint/pull/569

## [1.17.2] - 2025-12-28

### Fixed

- fix(docsrs): remove doc_auto_cfg ([#554])

[#554]: https://github.com/alloy-rs/ruint/pull/554

## [1.17.1] - 2025-12-26

### Changed

- Added `unsafe` to many unstable API functions in `algorithms` module, and
  documented their conditions of use (COU). ([#552])

[#552]: https://github.com/alloy-rs/ruint/pull/552

## [1.17.0] - 2025-09-24

### Added

- Support for [bincode 2](https://github.com/bincode-org/bincode) ([#516])
- Introduce `ark-ff-05` feature flag for conversion to `ark-ff@0.5` types ([#526])

### Changed

- MSRV bumped to 1.85 ([#503])
- Made `*next_power_of_two` and `*next_multiple_of` `const` ([#533])
- Reimplemented `TryFrom<f64>` for `Uint` to speed it up, fixing edge cases and removing `std` requirements ([#524])
- Reimplemented `From<Uint>` for `f64` and `f32` to speed it up, fixing edge cases and removing `std` requirements ([#535])

[#503]: https://github.com/alloy-rs/ruint/pull/503
[#516]: https://github.com/alloy-rs/ruint/pull/516
[#526]: https://github.com/alloy-rs/ruint/pull/526
[#533]: https://github.com/alloy-rs/ruint/pull/533
[#524]: https://github.com/alloy-rs/ruint/pull/524

## [1.16.0] - 2025-08-04

### Added

- Support [rkyv](https://github.com/rkyv/rkyv) ([#483])
- Added `bigdecimal` support ([#486])
- `PartialEq` and `PartialOrd` implementations for primitive integers; minor breaking change for type inference ([#491])

### Changed

- `to_base_be` and `core::fmt` trait implementations are available without the "alloc" feature ([#488])
- Greatly improved performance across the board, mainly in: conversions, fmt, div/rem, mul, add_mod, leading_zeros

### Fixed

- Check limb overflow in shift ops ([#476])

[#476]: https://github.com/alloy-rs/ruint/pull/476
[#483]: https://github.com/alloy-rs/ruint/pull/483
[#486]: https://github.com/alloy-rs/ruint/pull/486
[#488]: https://github.com/alloy-rs/ruint/pull/488
[#491]: https://github.com/alloy-rs/ruint/pull/491

## [1.15.0] - 2025-05-22

### Added

- Add `const fn` `const_is_zero`, `const_eq`, `bit*` ([#441])

### Changed

- Updated Pyo3. This is a **non-semver breaking change** to address a vulnerability reported on Pyo3. ([#460])
- Make `rotate*`, `*sh[lr]` functions `const` ([#441])

[#441]: https://github.com/alloy-rs/ruint/pull/441
[#460]: https://github.com/alloy-rs/ruint/pull/460

## [1.14.0] - 2025-03-25

### Added

- Add const `not` function ([#442])
- Make `leading_zeros`, `leading_ones`, `count_ones`, `count_zeros`, `bit_len`, `byte_len`, `is_power_of_two` functions `const` ([#442])
- `random`, `random_with`, `randomize`, `randomize_with` methods ([#444])
- rand 0.9 support ([#445])
- Add `const ONE` ([#448])

### Changed

- Update `try_from_{b,l}e_slice` documentation ([#439])

### Fixed

- Fix `checked_byte` bounds check and make it const ([#438])

[#438]: https://github.com/alloy-rs/ruint/pull/438
[#439]: https://github.com/alloy-rs/ruint/pull/439
[#442]: https://github.com/alloy-rs/ruint/pull/442
[#444]: https://github.com/alloy-rs/ruint/pull/444
[#445]: https://github.com/alloy-rs/ruint/pull/445
[#448]: https://github.com/alloy-rs/ruint/pull/448

## [1.13.1] - 2025-02-18

### Fixed

- Remove unused `hex` dependencies which broke `no_std` ([#433])

[#433]: https://github.com/alloy-rs/ruint/pull/433

## [1.13.0] - 2025-02-18

### Added

- Support for borsh @ 1.5 ([#416])
- `copy_le_to_slice` family to allow easier writing to pre-allocated buffers ([#424])
- add `Uint::checked_byte(idx: usize) -> Option<u8>` ([#429])

### Changed

- Unpin proptest ([#426])

### Fixed

- Update documentation related to `Uint::byte` and knuth divison ([#429])
- fix: swap bytes for `as_le_bytes` in big endian world ([#431])

[#416]: https://github.com/alloy-rs/ruint/pull/416
[#424]: https://github.com/alloy-rs/ruint/pull/424
[#426]: https://github.com/alloy-rs/ruint/pull/426
[#429]: https://github.com/alloy-rs/ruint/pull/429
[#431]: https://github.com/alloy-rs/ruint/pull/431

## [1.12.4] - 2024-12-16

### Added

- Added `Uint::square_redc`. ([#402])
- Support for diesel @ 2.2 ([#404])
- Support for sqlx @ 0.8 ([#400])
- Support for fastrlp @ 0.4 ([#401])
- Added support for [`subtle`](https://docs.rs/subtle) and [`der`](https://docs.rs/der) ([#399])

### Removed

- Support for sqlx @ 0.7. This is a breaking change, outside of
  regular semver policy, as 0.7 contains a security vulnerability  ([#400])

### Fixed

- `Uint::mul_redc` is now alloc free ([#402])

[#399]: https://github.com/alloy-rs/ruint/pull/399
[#400]: https://github.com/alloy-rs/ruint/pull/400
[#401]: https://github.com/alloy-rs/ruint/pull/401
[#404]: https://github.com/alloy-rs/ruint/pull/404
[#402]: https://github.com/alloy-rs/ruint/pull/402

## [1.12.3] - 2024-06-03

### Changed

- Use borrowing/carrying ops in add/sub, remove bound checks in shifts ([#366])
- Make `mul_mod` non-allocating ([#373])

### Fixed

- Add `alloc` requirement to `num-traits` feature [#363]

[#363]: https://github.com/alloy-rs/ruint/pull/363
[#366]: https://github.com/alloy-rs/ruint/pull/366
[#373]: https://github.com/alloy-rs/ruint/pull/373

## [1.12.1] - 2024-03-12

### Fixed

- docs.rs build ([#356])
- `uint!` in item position ([#360])

[#356]: https://github.com/alloy-rs/ruint/pull/356
[#360]: https://github.com/alloy-rs/ruint/pull/360

## [1.12.0] - 2024-02-27

### Added

- Wrap the `uint!` macro to allow usage without needing `uint` import ([#350])

### Fixed

- Overflow check in `overflowing_shr` implementation ([#347])

[#347]: https://github.com/alloy-rs/ruint/pull/347
[#350]: https://github.com/alloy-rs/ruint/pull/350

## [1.11.1] - 2023-11-18

### Fixed

- Typo in `Shr` implementation ([#343])

[#343]: https://github.com/alloy-rs/ruint/pull/343

### Added

-   Enable `SSZ` ([#344])

[#344]: https://github.com/alloy-rs/ruint/pull/344

## [1.11.0] - 2023-10-31

### Added

- `bytemuck` feature ([#292])
- `Uint::is_zero() -> bool` ([#296])
- `num-traits` features ([#298])
- `U768` alias ([#310])
- Improved `add` and `sub` performance ([#316])
- Made `add` and `sub` functions `const` ([#324])
- Made `{from,to}_{b,l}e_bytes` `const` ([#329])

### Fixed

- Restricted RLP decoding to match the RLP spec and disallow leading zeros ([#335])
- `leading_ones` failed for non-aligned sizes.

[#292]: https://github.com/alloy-rs/ruint/pull/292
[#296]: https://github.com/alloy-rs/ruint/pull/296
[#298]: https://github.com/alloy-rs/ruint/pull/298
[#310]: https://github.com/alloy-rs/ruint/pull/310
[#316]: https://github.com/alloy-rs/ruint/pull/316
[#324]: https://github.com/alloy-rs/ruint/pull/324
[#329]: https://github.com/alloy-rs/ruint/pull/329
[#335]: https://github.com/alloy-rs/ruint/pull/335

## [1.10.1] - 2023-07-30

### Fixed

- Fixed some support features ([#289])

[#289]: https://github.com/alloy-rs/ruint/pull/289

## [1.10.0] - 2023-07-30

### Added

- Support for `no_std` environments ([#274])
- `alloc` feature ([#277])

[#274]: https://github.com/alloy-rs/ruint/pull/274
[#277]: https://github.com/alloy-rs/ruint/pull/277

## [1.9.0] - 2023-07-25

### Added

- Introduce `ark-ff-04` feature flag for conversion to `ark-ff@0.4` types
- Support for [`alloy-rlp`](https://github.com/alloy-rs/rlp)
- MSRV (Minimum Supported Rust Version) is now set at 1.65.0, from previously undefined
- Implement `TryFrom<bool>` for `Uint`
- New method: `byte`

### Changed

- Make `serde::Deserialize` impl more permissive
- Use Ethereum `Quantity` encoding for serde serialization when human-readable
- Fix error in `from_base_be` that allowed instantiation of overflowing `Uint`
- Updated `fastrlp` to `0.3`, `pyo3` to `0.19`, and `sqlx-core` to `0.7`
- Improved `fastrlp` perfomance
- Improved `proptest` performance
- Made `support` module and its modules public
- Made more `algorithm` functions public
- Constified `as_le_slice` and `as_le_bytes`

### Removed

- Automatic detection of nightly features. Enable them instead with the `nightly` cargo feature
- Dependency on `derive_more`

### Fixed

- `from_base_le` implementation by reversing the input iterator

## [1.8.0] — 2023-04-19

### Added

- Support `bn-rs`, `serde` and `uint!` for `Bits`

### Fixed

- Serde human readable now encodes the empty bitstring as `0x0` and rejects zero prefixes.

## [1.7.0] — 2022-10-31

### Added

- Support `rlp` for `Bits`

### Fixed

- Edge case in which an overflow occurs when parsing a `Uint` with `uint!` ([#199]).

[#199]: https://github.com/alloy-rs/ruint/issues/199

## [1.6.0] — 2022-10-28

### Added

- `TryFrom<Uint> for usize`
- Bit type aliases (`B128`, `B160`, `B256`, `B512`, ...)
- `From` and `Into` trait implementations for `primitive-types` bit types
- Support for `bn-rs`
- Derive `Default` for `Bits`

### Changed

- (Breaking) Changed the arguments of `pow` and `log` to `Uint`.
- More efficient `wrapping_pow` implementation.

## [1.5.1] — 2022-10-24

### Changed

- Performance improvements in `wrapping_mul` and `from_bytes_be`.

## [1.5.0] — 2022-10-24

### Added

- Add `parity-scale-codec` support.
- Added unstable `algorithms::div` module and improved div algorithm.

## [1.4.1] — 2022-10-15

### Changed

- Made `primitive-types` version flexible.

## [1.4.0] — 2022-10-02

### Added

- Add `Pyo3` support.
- `from` now supports `Uint` arguments.
- `saturating_from`, `wrapping_from`, `to`, `wrapping_to`, `saturating_to`.
- `wrapping_from_limbs_slice`, `overflowing_from_limbs_slice`, `saturating_from_limbs_slice`.
- Add `zeroize` and `valuable` support.

### Changed

- `ToUintError` and `FromUintError` now contain wrapped value and other context.
- `from_uint` and `checked_from_uint` are now deprecated.

## [1.3.0] — 2022-06-08

### Added

- Added `inv_mod`, `mul_redc`, `gcd`, `gcd_extended`, `lcm`.
- Added `sqlx` support.

### Changed

- Renamed `ring_inverse` to `inv_ring`.

## [1.2.0] — 2022-06-03

### Added

- Added `reduce_mod`, `add_mod`, `mul_mod`, `pow_mod`.
- Added `num-bigint` and `ark-ff` support.
- Made `algorithms` public, but with unstable API for now.

### Changed

- Marked `Uint::as_limbs_mut` as unsafe.
- Unified `mul` implementations and move to `algorithms`.

### Fixed

- `uint!` macro incorrectly accepting hex digits in decimal.

## [1.1.0] — 2022-05-31

### Added

- Added `saturating_shl`.
- Added `approx_log`, `approx_log2`, `approx_log10` for `f64` log approximations.
- Added `approx_pow2` to construct from `f64` log2 approximation.
- Added `root` computing integer roots.

### Changed

- Made logarithms `usize` to match `BITS` in `pow`, `log` functions.
- Applied `track_caller` to div/rem ops to track div-by-zero easier.

## [1.0.0] — 2022-05-28

### Added

- Added comparison.
- Added add, sub, neg and sum functions.
- Added mul functions.
- Added division and remainder functions.
- Added pow and log functions.
- Added `next_power_of_two` and `next_multiple_of` functions.
- Added `checked_from_limb_slice` and `from_uint`.

### Changed

- `from_limb_slice` now handles arbitrary length slices.

## [0.3.0] — 2022-05-23

### Added

- All the binary operations (not, and, or, xor, shifts, rotate, etc)
- `Bits`, a newtype wrapped `Uint` restricted to non-numeric operations.
- Postgres `FromSql` support and JSON column support.
- `from_base_le` and `from_base_be` base conversion.
- `from_str_radix` string base conversion up to base64.
- `FromStr` trait with decimal, hex, octal and binary support.

### Changed

- `reverse_bits` is now by value instead of `&mut self`.

## [0.2.1] — 2022-05-18

### Added

- Extensive Postgres ToSql support supporting many column types.
- `TryFrom<Uint>` for primitive integer types.
- Added `From` conversions to `f32` and `f64`.
- Implement all rust formatting: `Debug`, `Display`, decimal, hex, etc.
- `>>=` operator.
- `to_base_le` and `to_base_le` base conversion spigots
- `reverse_bits`, `most_sigificant_bits` bit methods.
- Optimized `as_le_{slice,bytes)_*` accessors.

### Changed

- Rewrote `to_{be,le}_bytes_*` to use optimized methods. This has trickle-down
  effects for a lot of conversions and formatting.

## [0.2.0] — 2022-05-16

### Added

- Changelog
- CI test on stable Rust.
- Common bit-size aliases and nightly-only `Uint<BITS>` alias.
- Added `to_{be/le}_bytes_vec` and made `try_from_le_byte_iter` public.
- Added `rlp` and `fastrlp` support.
- Added `into_limbs`, `leading_zeros`, `bit_len`, `byte_len`, `checked_log2`.
- Added `primitive-types` support.

### Changed

- Changed to `Uint<BITS, LIMBS>` to get stable compatibility!
- Added generic `BYTES` parameter to `to_{be/le}_bytes`.
- Renamed `try_from_{be/le}_slice`.

## [0.1.0] — 2022-05-15

### Added

- Const-generic `Uint` structure.
- Basic `overflowing_add` implementation.
- Algorithms for division and gcd (currently unused).
- `uint!` and `const_for!` macros.
- Documentation with examples.
- Support for rand, arbitrary, quickcheck, proptest, serde
- Github actions for linting, testing, code coverage, cargo-audit.
- Pushed to crates.io.

<!-- links to version -->

[unreleased]: https://github.com/alloy-rs/ruint/compare/v1.21.0...HEAD
[1.21.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.21.0
[1.20.1]: https://github.com/alloy-rs/ruint/releases/tag/v1.20.1
[1.20.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.20.0
[1.19.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.19.0
[1.18.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.18.0
[1.17.2]: https://github.com/alloy-rs/ruint/releases/tag/v1.17.2
[1.17.1]: https://github.com/alloy-rs/ruint/releases/tag/v1.17.1
[1.17.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.17.0
[1.16.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.16.0
[1.15.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.15.0
[1.14.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.14.0
[1.13.1]: https://github.com/alloy-rs/ruint/releases/tag/v1.13.1
[1.13.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.13.0
[1.12.4]: https://github.com/alloy-rs/ruint/releases/tag/v1.12.4
[1.12.3]: https://github.com/alloy-rs/ruint/releases/tag/v1.12.3
[1.12.1]: https://github.com/alloy-rs/ruint/releases/tag/v1.12.1
[1.12.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.12.0
[1.11.1]: https://github.com/alloy-rs/ruint/releases/tag/v1.11.1
[1.11.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.11.0
[1.10.1]: https://github.com/alloy-rs/ruint/releases/tag/v1.10.1
[1.10.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.10.0
[1.9.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.9.0
[1.8.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.8.0
[1.7.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.7.0
[1.6.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.6.0
[1.5.1]: https://github.com/alloy-rs/ruint/releases/tag/v1.5.1
[1.5.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.5.0
[1.4.1]: https://github.com/alloy-rs/ruint/releases/tag/v1.4.1
[1.4.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.4.0
[1.3.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.3.0
[1.2.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.2.0
[1.1.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.1.0
[1.0.0]: https://github.com/alloy-rs/ruint/releases/tag/v1.0.0
[0.3.0]: https://github.com/alloy-rs/ruint/releases/tag/v0.3.0
[0.2.1]: https://github.com/alloy-rs/ruint/releases/tag/v0.2.1
[0.2.0]: https://github.com/alloy-rs/ruint/releases/tag/v0.2.0
[0.1.0]: https://github.com/alloy-rs/ruint/releases/tag/v0.1.0
