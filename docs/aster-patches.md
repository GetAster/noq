# Aster patch ledger: noq

This repository is Aster's fork of [n0-computer/noq](https://github.com/n0-computer/noq), the QUIC implementation used by iroh. Aster carries the patches listed below on top of upstream releases. Upstream maintainers are welcome to incorporate any of them, in whole or in part, at their discretion.

## Branch and tag model

- `main` is upstream `main` plus one commit: the Aster README preamble and this ledger. Nothing is built from `main`. It is refreshed with `git merge upstream/main` and is never reset or force-pushed. Ledger edits are commits on `main`, never on `upgrade/*`.
- `upgrade/<repo>-v<upstream version>` (for example `upgrade/iroh-v1.4.0`, `upgrade/iroh-blobs-v0.103.1`) is the patched integration line: the upstream release plus the patches in this ledger. A new upstream base always gets a new branch, cut from the upstream release tag; Aster-only fixes and re-pins append to the current branch. Per-minor names (`upgrade/iroh-blobs-v0.103`, `upgrade/salvo-v1.0`, …) are historical. Consumers pin commits on it. Published `upgrade/*` branches and tags are never rewritten; a failed attempt is superseded by new commits and a new version.
- Topic branches carry one change each, are named for the change (for example `feat/read-into`, `security/plumtree-bounds`), are based on the upstream release tag (or, for a patch that builds on another patch, on that prerequisite's commit, recorded in its row), and are cherry-picked with `git cherry-pick -x` onto the upgrade branch, so every upgrade-branch commit names its source.
- Version (option E, effective from the first publication after 1.4.2): `major.minor.P` with `P = 1000 * (upstream_patch + 1) + n`, where `n` (1 to 999) counts Aster's patch releases on that upstream version: upstream 1.4.0 plus our first release is `1.4.1001`, our third `1.4.1003`. Upstream patch numbers stay below 1000, so our numbers never collide with a crates.io release; caret requirements still match. `publish-native-stack.py check` in the Aster repository fails a new version outside that space or present on crates.io. Already published versions (1.4.2 and earlier) are grandfathered. A re-pin without a code change keeps the version and takes the tag suffix `-p<n>`.
- Tags: `aster-<repo>-v<published version>` (re-pins `aster-<repo>-v<published version>-p<n>`), created only after the Aster consumer trial passes against those exact commits, because tags cannot be moved.
- The fork manifest is `iroh-fork-manifest.toml` in the Aster repository (the only copy).
- Aster does not submit patches upstream; upstream maintainers are welcome to take any patch here.

Historical and current tag schemes in this repository:

- `aster-noq-v<version>`, for example `aster-noq-v1.0.0-rc.0`, `aster-noq-v1.0.1`, `aster-noq-v1.3.2`, `aster-noq-v1.4.0`, `aster-noq-v1.4.1`, `aster-noq-v1.4.2`, `aster-noq-v1.4.1001` to `aster-noq-v1.4.1004`, `aster-noq-v1.5.1001` to `aster-noq-v1.5.1003`, `aster-noq-v1.6.1001`, `aster-noq-v1.6.1002`, `aster-noq-v1.7.1001`, `aster-noq-v1.7.1002`, `aster-noq-v1.7.1003`.
- `aster-noq-v<version>-p<n>`, a later commit at the same crate version: `aster-noq-v1.0.0-p1` (the hand-rolled Windows UDP fix, since upstreamed; historical: under the current model a code change takes a new version, and `-p<n>` is for re-pins only).

## Current release

| Field | Value |
|---|---|
| Upstream base | `noq-v1.7.0` (`192aa482b8f4cdbf39f97b757cebb6b4a787f023`) |
| Integration branch | `upgrade/noq-v1.7.0` |
| Tag | `aster-noq-v1.7.1004` (previous pin `aster-noq-v1.7.1003`) |
| Pinned commit | `cc9635298090a6659ab72b9feb5a0d8cebee8abf` |
| Crate version | 1.7.1004 |
| Crates | `noq`, `noq-udp`, `noq-proto` (all three published to the Aster registry) |
| Source repository | `https://forge.emrul.dev/Aster/noq.git` |

The Aster registry (`sparse+https://forge.emrul.dev/api/packages/Aster/cargo/`) also carries unmodified "bridge" republications of crates that depend on noq, so that an alternate-registry build never pulls a second, crates.io copy of noq. Each is the crates.io source with only `Cargo.toml` dependency metadata rewritten; publication verifies the crates.io archive checksum.

| Bridge | Source | Commit | Version | Rewrites |
|---|---|---|---|---|
| `irpc` | `https://github.com/n0-computer/irpc` | `8b1a2c1b0a1c929f311fd6c5ecf892a827a4e0cb` (tag `v1.0.0`) | 1.0.0 | `noq`, `iroh` |
| `netwatch` | `https://github.com/n0-computer/net-tools` | `900a2e64d244f21bbf0dfd610506d511fae5a45a` (tag `netwatch-v0.20.3`) | 0.20.3 | `noq-udp` |
| `portmapper` | `https://github.com/n0-computer/net-tools` | `900a2e64d244f21bbf0dfd610506d511fae5a45a` (tag `portmapper-v0.20.3`) | 0.20.3 | `netwatch` |

`netwatch` still depends on `noq-udp`, so its bridge moves with iroh: 0.19.3 for iroh 1.3.0 to 1.4.x, 0.20.2 for iroh 1.5.0 (iroh 1.5.0 requires `netwatch` and `portmapper` 0.20.2; `^0.19.3` would not admit it). irpc 1.0.0 is a new bridge version (iroh-blobs 0.105.0 requires `irpc = "1.0.0"`): it has `noq = "^1"` twice and an optional `iroh = "^1"` dependency (default feature, plus a dev-dependency), so it rewrites both `noq` and `iroh`. The published 0.17.0 and 0.19.3 bridges stay on the registry for old consumers. netwatch 0.20.2 depends on `netdev = "0.47.0"` on every target; Aster pins netdev through the `Aster/netdev` fork (`aster-netdev-v0.47.1001`, git patch entry, not a registry crate).

Bootstrap pin block for source-tree builds (consumers install a versioned Aster SDK release instead and must not copy this):

```toml
[patch.crates-io]
noq       = { git = "https://forge.emrul.dev/Aster/noq.git", rev = "cc9635298090a6659ab72b9feb5a0d8cebee8abf" }
noq-udp   = { git = "https://forge.emrul.dev/Aster/noq.git", rev = "cc9635298090a6659ab72b9feb5a0d8cebee8abf" }
noq-proto = { git = "https://forge.emrul.dev/Aster/noq.git", rev = "cc9635298090a6659ab72b9feb5a0d8cebee8abf" }
```

The Aster iroh fork pins noq in its own `[patch.crates-io]` (see the iroh fork's ledger, row 3), and the iroh-blobs, iroh-docs, iroh-gossip and iroh-util forks pin it in theirs. Those blocks name 1.7.1004's commit (`cc9635298`): iroh 1.7.1002-p1 and the re-pinned iroh-util, iroh-gossip, iroh-blobs and iroh-docs, whose tags come with the next Aster release. Salvo 1.3.1004 pins the same commit for its `quinn` alias and vendored h3-quinn.

### `upgrade/noq-v1.7.0` stack

Every patch of the 1.6 line except rows 33 and 34, which upstream absorbed (see "Upstreamed or dropped"), plus `retry-tag-backend`, `bbr3-renew-app-limited-marker` and `bbr3-ack-sampling`. Two port conflicts were resolved on intent: `bbr3-default`'s test harness keeps upstream's `mtu_discovery_config: None` beside `cubic_transport_config()`, and `adaptive-loss-thresholds` keeps upstream's `emit_packet_lost(path_id, …)` qlog call. `pacer-zero-delay`'s test passes upstream's new `rtt_sampled` argument, and `bbr3-default` pins `pad_to_mtu` to CUBIC like the other tests that assume an unpaced burst (under BBRv3 and upstream's #922 the second datagram is paced by about 30 µs).

| Commit | Subject |
|---|---|
| `eda2ef1e5` | feat(proto,noq): add read_into(&mut [u8]) for zero-copy reads into caller buffers |
| `6c0b5d680` | feat(noq): add poll-based connection driver for FFI/non-Tokio consumers |
| `49722a82d` | chore: run cargo fmt after 1.0.1 patch port |
| `d8f3d8470` | fix: address rust 1.96 clippy lints in read_into and poll_driver patches |
| `f50858420` | fix(noq): split GSO batches and surface peer-opened streams in poll_driver |
| `e762fec98` | test(noq): cover read_into edge cases and poll_driver loopback |
| `982a95c0d` | fix(noq): read_to_end after end of stream returns empty, not ClosedStream |
| `5c7e01b16` | test(proto): let the test driver hold several connections per endpoint |
| `6f32d4e3f` | fix(proto): close a connection on a stateless reset from any of its paths |
| `b65cdd045` | chore: run cargo fmt over the patch code after the 1.4.0 port |
| `f79529299` | fix(proto): row 31 on noq 1.4.0: alloc/core imports for no_std noq-proto, drop unused import |
| `dc5e2e648` | fix(proto): read_into with an empty buffer returns Ok(0) and leaves the stream unchanged |
| `1414f7bd7` | experiment(bbr3): reset probe feedback state per draft 06 |
| `8167cdaf1` | fix(bbr3): grow the probe inflight cap in packet-sized increments |
| `deca2bd60` | test(proto): keep the stream-buffer-spans regression tests on noq 1.5.0 |
| `ffe6431ae` | fix(proto): never return a zero pacing delay at a controller-supplied rate |
| `5baef9c96` | feat(proto): default TransportConfig to BBRv3 |
| `9d1a434c9` | perf(proto): maintain BBRv3 packet history incrementally |
| `5526f9620` | fix(proto): adapt the reordering thresholds per path on spurious loss |
| `4a9118e2e` | fix(bbr3): save the undo state at the first loss of a round only |
| `1c966dcc7` | feat(proto): report the path's minimum RTT in PathStats |
| `27668b2a8` | fix(proto): accept the handshake on another of our addresses from the same peer |
| `261adca44` | fix(bbr3): bound the ack-aggregation budget for app-limited flows |
| `25c51a7ce` | feat(bbr3): make the loss threshold a Bbr3Config setting |
| `ef32987ae` | feat: default to aws-lc-rs instead of ring |
| `ec13dd7cd` | fix(udp): preserve explicit IPv4 bindings on Apple |
| `ecb5e8347` | test(proto): use the shared rounding helper in the BBR harness |
| `54a3fe58f` | chore: run cargo fmt over the patch code after the 1.7.0 port |
| `048b53eef` | chore: release noq 1.7.1001 |
| `273667c24` | fix(proto): compute the Retry integrity tag with the linked crypto backend |
| `7f499557a` | chore: release noq 1.7.1002 |
| `0c11bbdfe` | fix(bbr3): renew the application-limited marker after an ACK |
| `9b43192da` | test(proto): exercise BBRv3 sparse-to-bulk QUIC transitions |
| `b363c2e1a` | fix(bbr3): update the model from a complete ACK sample |
| `71a6469cd` | chore: release noq 1.7.1003 |
| `6b70e8074` | fix(bbr3): mark the connection app-limited throughout PROBE_RTT |
| `db8a51b09` | feat(streams): grow a stream's receive window while it is read |
| `ad4377b59` | fix(streams): measure the read rate over a round trip before growing |
| `a32bb03f7` | docs(streams): state that windows do not shrink |
| `cc9635298` | chore: release noq 1.7.1004 |

### `upgrade/noq-v1.6.0` stack (previous line)

| Commit | Subject |
|---|---|
| `5e49d7604` | feat(proto,noq): add read_into(&mut [u8]) for zero-copy reads into caller buffers |
| `aada40680` | feat(noq): add poll-based connection driver for FFI/non-Tokio consumers |
| `4202d1e74` | chore: run cargo fmt after 1.0.1 patch port |
| `f46ef6f3d` | fix: address rust 1.96 clippy lints in read_into and poll_driver patches |
| `2d27400bf` | fix(noq): split GSO batches and surface peer-opened streams in poll_driver |
| `5f2b4b291` | test(noq): cover read_into edge cases and poll_driver loopback |
| `a6f7d236a` | fix(noq): read_to_end after end of stream returns empty, not ClosedStream |
| `d6c9fe827` | test(proto): let the test driver hold several connections per endpoint |
| `338668847` | fix(proto): close a connection on a stateless reset from any of its paths |
| `b1b92e96f` | chore: run cargo fmt over the patch code after the 1.4.0 port |
| `a0fd29af9` | fix(proto): row 31 on noq 1.4.0: alloc/core imports for no_std noq-proto, drop unused import |
| `2441a9391` | fix(proto): read_into with an empty buffer returns Ok(0) and leaves the stream unchanged |
| `bec63769f` | experiment(bbr3): reset probe feedback state per draft 06 |
| `03a387030` | fix(bbr3): grow the probe inflight cap in packet-sized increments |
| `f37656603` | test(proto): keep the stream-buffer-spans regression tests on noq 1.5.0 |
| `7d51e1ccb` | fix(proto): never return a zero pacing delay at a controller-supplied rate |
| `1b48afc22` | feat(proto): default TransportConfig to BBRv3 |
| `027048660` | perf(proto): maintain BBRv3 packet history incrementally |
| `8508e5012` | fix(proto): adapt the reordering thresholds per path on spurious loss |
| `8a4c79770` | fix(bbr3): save the undo state at the first loss of a round only |
| `d22f4c004` | feat(proto): report the path's minimum RTT in PathStats |
| `a1d876777` | fix(proto): accept the handshake on another of our addresses from the same peer |
| `732799fd0` | fix(bbr3): bound the ack-aggregation budget for app-limited flows |
| `b3adb9ccd` | feat(bbr3): make the loss threshold a Bbr3Config setting |
| `1e5cd207f` | feat: default to aws-lc-rs instead of ring |
| `9340053bc` | fix(proto): an error-driven close is actually sent to the peer |
| `5c6eace57` | fix(udp): preserve explicit IPv4 bindings on Apple |
| `95ef0cef3` | test(proto): use the shared rounding helper in the BBR harness |
| `1f3a09c4a` | chore: release noq 1.6.1001 |
| `36465beb4` | test(proto): pin that an idle timeout transmits no CONNECTION_CLOSE |
| `94d26caa9` | test(proto): a split ClientHello with an unserved ALPN transmits the close |
| `569c577a8` | test(proto): a split ClientHello's rejection reaches the client |
| `b148f2cc8` | fix(proto): a closed handshake answers the client's retransmissions |
| `ce683fc17` | chore: release noq 1.6.1002 |

### `upgrade/noq-v1.5.0` stack

Cut from the upstream tag `noq-v1.5.0` (`c7b87d584`): 24 patch commits and one release commit, replayed in the trial order. Registry state when this was written: Aster's registry serves 1.0.1, 1.3.0, 1.3.1, 1.3.2, 1.4.0, 1.4.2 and 1.4.1001 to 1.4.1004; 1.4.1 and 1.4.3 were tagged or built but never published. Upstream `noq-v1.5.0` carries version 1.5.0, below the Aster series, so the first Aster release on this base is `1.5.1001`. The release commit sets noq, noq-proto and noq-udp to 1.5.1001 and raises the `noq-proto` and `noq-udp` requirements in `noq/Cargo.toml` from `1.3.0` to `1.5.1001`: the upstream requirement is loose enough to resolve a crates.io copy. `bench`, `perf` and `fuzz` are `publish = false` and keep their upstream versions. Row `stream-buffer-spans` is absorbed upstream and is a tests-only commit here.

| Commit | Subject | Source |
|---:|---|---|
| `e5618d8af` | feat(proto,noq): add read_into(&mut [u8]) for zero-copy reads into caller buffers | `-x` of `cd67e998d` (row 1) |
| `66f10fa1e` | feat(noq): add poll-based connection driver for FFI/non-Tokio consumers | `-x` of `6cfa2568a` (row 2) |
| `56c34a870` | chore: run cargo fmt after 1.0.1 patch port | `-x` of `b2711a973` (row `fmt`) |
| `ff3f3a2d1` | fix: address rust 1.96 clippy lints in read_into and poll_driver patches | `-x` of `c15dc5544` (row `lints`) |
| `fcf7c0ba6` | fix(noq): split GSO batches and surface peer-opened streams in poll_driver | `-x` of `30c50860c` (row 2) |
| `c8d7b867b` | test(noq): cover read_into edge cases and poll_driver loopback | `-x` of `67c136445` (rows 1 and 2 tests) |
| `15f8dcd21` | fix(noq): read_to_end after end of stream returns empty, not ClosedStream | `-x` of `5d67f7195` (row `eos`) |
| `89f0d193e` | test(proto): let the test driver hold several connections per endpoint | `-x` of `f4ae698fc` (row 31, topic `fix/incoming-reset-tokens-v1.5.0`) |
| `2be8726a3` | fix(proto): close a connection on a stateless reset from any of its paths | `-x` of `4be718e40` (row 31, same topic) |
| `4166f5e18` | chore: run cargo fmt over the patch code after the 1.4.0 port | `-x` of `dd9c07514` (row `fmt`) |
| `366d8b951` | fix(proto): row 31 on noq 1.4.0: alloc/core imports for no_std noq-proto, drop unused import | `-x` of `b392ac5a4` (row 31, same topic) |
| `c364f5d6c` | fix(proto): read_into with an empty buffer returns Ok(0) and leaves the stream unchanged | `-x` of `e138284e8` (row 1) |
| `e5acfd0c8` | experiment(bbr3): reset probe feedback state per draft 06 | `-x` of `a63916257` (row `bbr3-probe-feedback`) |
| `307bb833a` | fix(bbr3): grow the probe inflight cap in packet-sized increments | `-x` of `910abb85c` (row `bbr3-probe-growth`) |
| `a056da8db` | test(proto): keep the stream-buffer-spans regression tests on noq 1.5.0 | `-x` of `900d13eda` (tests only, topic `fix/stream-buffer-compaction-v1.5.0`; the code is upstream) |
| `dccf13a2b` | fix(proto): never return a zero pacing delay at a controller-supplied rate | `-x` of `fcfe0994b` (row `pacer-zero-delay`) |
| `b3e9f34f9` | feat(proto): default TransportConfig to BBRv3 | `-x` of `31cdf75ac` (row `bbr3-default`) |
| `3472bc176` | perf(proto): maintain BBRv3 packet history incrementally | `-x` of `57c19a744` (row `bbr3-incremental-history`) |
| `627dce0c5` | fix(proto): adapt the reordering thresholds per path on spurious loss | `-x` of `3ba071bd9` (row `adaptive-loss-thresholds`) |
| `0679dddfb` | fix(bbr3): save the undo state at the first loss of a round only | `-x` of `e73810709` (row `bbr3-note-loss`) |
| `c7d1d33b0` | feat(proto): report the path's minimum RTT in PathStats | `-x` of `bd717d1e1` (row `path-stats-min-rtt`) |
| `7b3c33824` | fix(proto): accept the handshake on another of our addresses from the same peer | `-x` of `f651040c2` (row `handshake-local-address`) |
| `4a1c73d5e` | fix(bbr3): bound the ack-aggregation budget for app-limited flows | `-x` of `1e0ddf3ba` (row `bbr3-ack-aggregation-bound`) |
| `7e95ad430` | feat(bbr3): make the loss threshold a Bbr3Config setting | `-x` of `d8f995208` (row `bbr3-loss-threshold`) |
| `819373faf` | chore: release 1.5.1001 under the fork version rule | release commit (tag `aster-noq-v1.5.1001`) |

### `upgrade/noq-v1.4.0` stack (previous line)

Upstream `noq-v1.4.0` already carried version 1.4.0, which Aster's registry had never served, so the 1.4.0 release had no release commit. 1.4.1, 1.4.2, 1.4.1001, 1.4.1002, 1.4.1003 and 1.4.1004 each end in a release commit; 1.4.3 (`de89867c9`) was superseded by 1.4.1001 before any publication or tag.

| Commit | Subject | Source |
|---:|---|---|
| `f614cd043` | feat(proto,noq): add `read_into(&mut [u8])` for zero-copy reads into caller buffers | `-x` of `cd67e998d` (row 1; rewritten onto upstream's `VecDeque` assembler) |
| `d378ece18` | feat(noq): add poll-based connection driver for FFI/non-Tokio consumers | `-x` of `6cfa2568a` (row 2) |
| `c80473141` | chore: run cargo fmt after 1.0.1 patch port | `-x` of `b2711a973` (row `fmt`; hunks in upstream-only files dropped) |
| `72c1d777a` | fix: address rust 1.96 clippy lints in read_into and poll_driver patches | `-x` of `c15dc5544` (row `lints`) |
| `5c77621f1` | fix(noq): split GSO batches and surface peer-opened streams in poll_driver | `-x` of `30c50860c` (row 2) |
| `5da9ef194` | test(noq): cover read_into edge cases and poll_driver loopback | `-x` of `67c136445` |
| `7dcc5579c` | fix(noq): read_to_end after end of stream returns empty, not ClosedStream | `-x` of `5d67f7195` (row `eos`) |
| `4fe94b847` | test(proto): let the test driver hold several connections per endpoint | `-x` of `f4ae698fc` (row 31) |
| `4be718e40` | fix(proto): close a connection on a stateless reset from any of its paths | `-x` of `2c65fd452` (row 31; merged with upstream's `retire_cids()`) |
| `dd9c07514` | chore: run cargo fmt over the patch code after the 1.4.0 port | new (row `fmt`; rewraps a row 1 test in `assembler.rs`) |
| `b392ac5a4` | fix(proto): row 31 on noq 1.4.0: alloc/core imports for no_std noq-proto, drop unused import | new (row 31) |
| `535bd8840` | fix(proto): read_into with an empty buffer returns Ok(0) and leaves the stream unchanged | `-x` of `e138284e8` (row 1) |
| `786f7ccda` | experiment(bbr3): reset probe feedback state per draft 06 | `-x` of `a63916257` (row `bbr3-probe-feedback`) |
| `ae28c2bae` | fix(bbr3): grow the probe inflight cap in packet-sized increments | `-x` of `910abb85c` (row `bbr3-probe-growth`) |
| `f5e70a515` | fix(proto): coalesce receive spans before enforcing the chunk cap | `-x` of `69a1df075` (row `stream-buffer-spans`) |
| `bde811195` | fix(proto): preserve lower offsets when compacting unordered reads | `-x` of `3ae189bba` (row `stream-buffer-spans`) |
| `21d11b4b9` | fix(proto): never return a zero pacing delay at a controller-supplied rate | `-x` of `fcfe0994b` (row `pacer-zero-delay`) |
| `cf212124f` | feat(proto): default TransportConfig to BBRv3 | `-x` of `31cdf75ac` (row `bbr3-default`) |
| `13dcb5b7f` | chore: release 1.4.1 with the BBRv3 fixes, stream-buffer compaction and BBRv3 default | release commit (tag `aster-noq-v1.4.1`) |
| `b591a4994` | perf(proto): maintain BBRv3 packet history incrementally | `-x` of `57c19a744` (row `bbr3-incremental-history`) |
| `a3c70b7af` | chore: release 1.4.2 with incremental BBRv3 packet history | release commit (tag `aster-noq-v1.4.2`) |
| `1826c407e` | fix(proto): adapt the reordering thresholds per path on spurious loss | `-x` of `3ba071bd9` (row `adaptive-loss-thresholds`) |
| `8c3257ad8` | fix(bbr3): save the undo state at the first loss of a round only | `-x` of `e73810709` (row `bbr3-note-loss`) |
| `33d4a6d89` | feat(proto): report the path's minimum RTT in PathStats | `-x` of `bd717d1e1` (row `path-stats-min-rtt`) |
| `de89867c9` | chore: release 1.4.3 with adaptive loss thresholds and the path's minimum RTT | superseded release commit (never published or tagged) |
| `379f73677` | chore: release 1.4.1001 under the fork version rule | release commit (tag `aster-noq-v1.4.1001`) |
| `43f83f96e` | fix(proto): accept the handshake on another of our addresses from the same peer | `-x` of `f651040c2` (row `handshake-local-address`) |
| `4e193fb2d` | chore: release 1.4.1002 under the fork version rule | release commit (tag `aster-noq-v1.4.1002`) |
| `f040da9f2` | fix(bbr3): bound the ack-aggregation budget for app-limited flows | `-x` of `1e0ddf3ba` (row `bbr3-ack-aggregation-bound`) |
| `292f5c1ef` | chore: release 1.4.1003 under the fork version rule | release commit (tag `aster-noq-v1.4.1003`) |
| `94bf20c1c` | feat(bbr3): make the loss threshold a Bbr3Config setting | `-x` of `d8f995208` (row `bbr3-loss-threshold`) |
| `975b8c8c9` | chore: release 1.4.1004 under the fork version rule | release commit (tag `aster-noq-v1.4.1004`) |

## Patches

Row numbers are stable patch ids shared across Aster's iroh-family forks (iroh, iroh-blobs, iroh-docs, iroh-gossip, iroh-util, noq), so a commit message that says "row 31" resolves here. Patches without a number have a short name instead.

| Id | Topic branch | What | Why / what in Aster depends on it | Commits (topic / upgrade) | Status | Conflict or porting notes |
|---|---|---|---|---|---|---|
| 1 | none recorded (original commit `b2982a787`) | Adds `read_into(&mut [u8])` and `poll_read_into` so receive data is copied straight into caller-owned buffers without intermediate `Bytes` handles. Files: `noq-proto/src/connection/assembler.rs`, `noq-proto/src/connection/streams/recv.rs`, `noq/src/recv_stream.rs`. | `aster_transport_core::CoreRecvStream::read_exact_into` uses `noq::RecvStream::read_into` for lower-allocation frame reads; the FFI and the Python/TypeScript native call paths use `read_exact_into`. | `b2982a787` (original) / `f614cd043` on `upgrade/noq-v1.4.0` (`-x` of `cd67e998d`), plus lint fixes `72c1d777a`, tests `5da9ef194` and the empty-buffer fix `e138284e8` on `fix/read-into-empty-buffer` (based on `b392ac5a4`, the upgrade branch it fixes) / `535bd8840`; on `upgrade/noq-v1.5.0`: `e5618d8af`, `c8d7b867b` (tests), `c364f5d6c` (empty-buffer fix) | carried; carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | High conflict risk in `noq-proto` stream/assembler internals. Preserve ordered-only semantics, cancel safety, EOF as `Ok(None)` at the public async layer, and the tests/proptests that prove byte correctness. Port before row 2. On 1.4.0 upstream replaced the assembler's `BinaryHeap` with a sorted `VecDeque` (#823), so `Assembler::read_into` was rewritten onto it; the rewrite was reviewed independently and found sound. `Chunks::read_into` with an empty buffer returns `Ok(0)` before the stream-state checks, as `next(0)` does (before the fix it reported `Blocked` while data was buffered, or finished the stream before the caller had seen its end). Tests: `read_into_after_cancelled_read_to_end_is_closed` (a dropped `read_to_end` leaves the stream unordered; `read_into` must return `ClosedStream`, not panic) and `read_into_roundtrip_and_eof` (200 KB uni stream byte-exact, EOF as `Ok(None)` repeatedly), in `noq/src/tests.rs`, and `read_into_empty_buffer_is_a_no_op` in `noq-proto/src/tests/mod.rs`. |
| 2 | none recorded (original commit `00cd03857`) | Adds `noq::poll_driver`, a synchronous poll-based QUIC driver over `noq-proto` for FFI or foreign runtimes that do not want a Tokio-owned endpoint. Since 1.3.0 it also has `PollEvent::StreamOpened` + `PollDriver::accept_stream`, and sends each GSO segment as its own datagram (`30c50860c`). Files: `noq/src/lib.rs`, `noq/src/poll_driver.rs`. | Intended for the Go/Java/.NET/C ABI bridges. Re-exported as `iroh::poll_driver` (iroh fork row 4) so FFI code depends on one public crate. No Aster Rust code consumes `poll_driver` today; only plans in the Aster repository's `ffi_spec/` reference it. | `00cd03857` (original) / `d378ece18` (`-x` of `6cfa2568a`) + fix `5c77621f1` (`-x` of `30c50860c`) on `upgrade/noq-v1.4.0`, plus lint fixes `72c1d777a` and tests `5da9ef194`; on `upgrade/noq-v1.5.0`: `66f10fa1e`, `fcf7c0ba6`, `c8d7b867b` (tests) | carried; carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Very high conflict risk on every noq release: it touches the sans-IO endpoint/connection public APIs. Port after row 1; re-check `ConnectionHandle`, `StreamId`, endpoint events, path events and transmit APIs against the new `noq-proto`. `poll_driver_loopback_bi_stream_echo` must pass (two `PollDriver`s on non-blocking std sockets driven synchronously: handshake, open bi, 256 KiB under flow control, server accepts via `StreamOpened`/`accept_stream`, reads to EOF via `stream_recv`, echoes, client reads the echo to EOF; 10/10 consecutive passes when added). `30c50860c` is an additive public-API change on an Aster-only module. |
| `fmt` | none (bookkeeping) | `cargo fmt` over the patch code. | Upstream tags are not rustfmt-clean under the current toolchain once the patches are applied (`noq-v1.3.0` itself is not rustfmt-clean under rustfmt 1.96 at the line the fixup rewraps). | `84a8df77a` (1.0.1 wave) / `c80473141` (`-x` of `b2711a973`) + `dd9c07514` on `upgrade/noq-v1.4.0`; on `upgrade/noq-v1.5.0`: `56c34a870`, `4166f5e18` | carried; carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Conflicted on the 1.3.0 port in `noq-proto/src/connection/state.rs` (see History). On 1.4.0 its hunks in the upstream-only files `noq-proto/src/connection/state.rs` and `noq-proto/src/packet.rs` were dropped: the fmt commits touch only files the patches change, never upstream-only files. Upstream `noq-v1.4.0` is not rustfmt-clean under our toolchain, so `cargo fmt --all --check` cannot pass; check only the files the patches touch (see Validate). Re-run rather than cherry-pick if it conflicts. | On 1.5.0 the commit picked from the published 1.4.0 form is `4166f5e18` (`-x` of `dd9c07514`). The scoped fmt check on 1.5.0 reports two hunks, both in `noq-proto/src/config/transport.rs` (lines 1 and 8), which are identical at the upstream tag `noq-v1.5.0` (`git show noq-v1.5.0:... | rustfmt --check`), so they are not patch code.
| `lints` | none | Fixes rust 1.96 clippy lints that fire on the row 1 and row 2 code: `manual_let_else`, `needless_range_loop`, `useless_nonzero_new_unchecked`, `collapsible_if`, and `#[allow(clippy::large_enum_variant)]` on `PollEvent`. | Keeps `cargo clippy --workspace --all-targets -- -D warnings` clean. | `c84091f4c` (1.0.1 wave) / `72c1d777a` (`-x` of `c15dc5544`) on `upgrade/noq-v1.4.0`; on `upgrade/noq-v1.5.0`: `ff3f3a2d1` | carried; carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Cherry-pick rows 1 and 2 from the latest upgrade branch, which already include these fixes. |
| `eos` | none recorded | `read_to_end` on a stream whose end has already been read returns an empty buffer instead of `Read(ClosedStream)`; a stored reset was masked the same way and is fixed too. Released as noq 1.3.1 (`867a3a9a3`), because 1.3.0 was already published. | Regression in upstream #794: `read_to_end` queried proto's ordered mode before the wrapper's `all_data_read` flag, and proto frees a stream once its FIN is read, so draining an already-finished stream with `read_to_end(0)` errored. iroh-docs' close sequence does exactly that: its `tests/sync.rs` (`sync_simple`, `test_sync_via_relay`, `sync_redrives_known_missing_content_after_resync`) failed every sync's accept-side close. | none / `5d67f7195` + release `867a3a9a3` on `upgrade/noq-v1.3.0`; `7dcc5579c` (`-x` of `5d67f7195`) on `upgrade/noq-v1.4.0`; on `upgrade/noq-v1.5.0`: `15f8dcd21` | carried; carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Upstream `main` (`5af2505d9`) had no fix when this was written, nor did `noq-v1.4.0`. Drop when an upstream release returns empty from `read_to_end` after end of stream. Test: `read_to_end_after_end_of_stream_is_empty`. Validation: noq lib 37 (3 ignored), clippy `-D warnings`. |
| 31 | `fix/incoming-reset-tokens` (based on `867a3a9a3`, not on the upstream tag) | A stateless reset was accepted only when it matched path 0's transport-parameter token. A path opened with a fresh CID never had its token installed at the endpoint; the endpoint routed every reset to `PathId::ZERO`, where the connection dropped it as coming from an unexpected remote or a discarded path; and the connection compared only the TP token, not in constant time. Now `create_path` and a first PATH_NEW_CONNECTION_ID for an open path install that path's token, registered for that path's remote; the reset table records the token's path and routes there; and the connection compares the datagram in constant time with the active token of every open, non-abandoned path to that remote (`is_stateless_reset`). Datagrams under 21 bytes are never resets (RFC 9000 §10.3). A match on any path closes the connection; an abandoned path's retired token never matches (draft-ietf-quic-multipath-21 §3.4, §3.4.2). Files: `noq-proto/src/connection/mod.rs`, `noq-proto/src/endpoint.rs`, `noq-proto/src/connection/packet_crypto.rs`, `noq-proto/src/cid_queue.rs`, `noq-proto/src/lib.rs`, `noq-proto/src/tests/{stateless_reset,util,mod}.rs`. | Root cause 2 of the Aster restart/reconnect investigation (Aster repository, `docs/_internal/investigations/2026-10-15-restart-reconnect.md`): once iroh selects a direct path (path ≥ 1), a restarted peer's reset was ignored and the dead connection stayed Active until the 30 s idle timeout. Needed together with iroh fork row 32 (deterministic reset key). | `f4ae698fc` + `2c65fd452` / same commits on `upgrade/noq-v1.3.0` (fast-forward), released as 1.3.2 at `e75f3a555`; `4fe94b847` + `4be718e40` (`-x`) + no_std import fix `b392ac5a4` on `upgrade/noq-v1.4.0`; on `upgrade/noq-v1.5.0`: `2be8726a3`, `366d8b951`, `89f0d193e` | carried; carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | **Stand-in for upstream n0-computer/noq#437. Drop when a released noq containing the fix is pinned.** Medium conflict risk in the endpoint reset table and `create_path`/NEW_CONNECTION_ID handling. #296 (closed as misguided) and #275 (CID/token cleanup on discard) are not prerequisites. On 1.4.0 the change was merged with upstream's new `retire_cids()` (#823, CID retirement limits); the merge was reviewed independently and found sound, and `b392ac5a4` adds the `alloc`/`core` imports no_std `noq-proto` needs. The test-driver commit gives `TestEndpoint::drive_outgoing` per-connection events and timers (needed for two live connections). Tests: 5 in `tests::stateless_reset` (unknown-CID reset closes only the token holder; wrong token, wrong remote and 20-byte datagram ignored, 21-byte closes; reset on path 1 with path 0 open; reset after path 0 discarded; abandoned-path token ignored). Both multipath cases fail without the change and without each of its three parts. noq-proto 435, noq 37 (3 ignored), clippy `--workspace --all-targets -D warnings` and fmt clean. | On 1.5.0 one conflict, in `noq-proto/src/connection/packet_crypto.rs` imports: upstream #869 (per-path key-update boundary) added `IntMap` and `PathIdKey`, ours drops `ResetToken` and `RESET_TOKEN_SIZE`; resolved by keeping upstream's imports and dropping the two we no longer use. The patch is re-cut on `noq-v1.5.0` as topic `fix/incoming-reset-tokens-v1.5.0` (`16e1bcd8c`: test driver `89f0d193e`, reset fix `2be8726a3`, no_std fix `366d8b951`, each `-x` of the 1.4.0 forms) and picked from there. Still carried: upstream has not taken #437.
| 32 | `defaults-aws-lc` (based on `noq-v1.5.0`, the upstream tag) | The `noq-proto` and `noq` default feature sets move from `ring` to `aws-lc-rs`; `ring` and `rustls-ring` stay as opt-in features. The rustls cfg trap (ring wins when both provider features are on) is unchanged: the fix is that Aster's artifact graphs never enable ring. Files: `noq-proto/Cargo.toml`, `noq/Cargo.toml`. | D4 of the FIPS investigation (ring leaves every Aster artifact's normal graph, 2026-12-02 evaluation): the whole iroh stack moves to aws-lc-rs defaults in one wave, and noq is the bottom of that stack. Behaviour for non-Aster consumers of the fork changes (defaults are a fork-level choice; the ledger records it). | `a9e1fd929` (topic) / `-x` onto `upgrade/noq-v1.5.0` + release `1c5f80cf` | carried (1.5.1002, `aster-noq-v1.5.1002`) | None: only feature lines, no source changes. Validation: `cargo test -p noq-proto -p noq -p noq-udp` 554 passed, 0 failed, 6 ignored (noq 41, noq-proto 497, noq-udp 3 + 9, doctests 1 + 3), the same as 1.5.1001; clippy and fmt clean. Consumers: iroh 1.5.1003 and Salvo 1.2.2003 move in the same wave (single-Noq-source coupling), the satellites re-pin. **Consumer-trial caveat:** the tag is suite-qualified, not consumer-trial-qualified — portal-agent hits only its documented host-ffmpeg limitation at any pin, and the registry consumers trial after publication; the release-candidate pipeline on the next Aster release is the consumer gate. |
| `apple-pktinfo-bound-socket` | `fix/apple-pktinfo-bound-socket` (based on `noq-v1.6.0`) | Omit IPv4 source-selection ancillary data for explicitly bound Apple sockets in both send paths. Keep explicit source selection for wildcard binds. | Upstream `45dedb478` exposed the older Apple kernel binding issue (CVE-2025-43359) during normal sends from explicitly bound sockets. | `a18f969e6` / `5c6eace57` | carried in 1.6.1001 | Drop once Aster's minimum macOS version is 15.7 or later. On macOS 15.5, `ipv4_send_preserves_explicit_binding` failed with only the production fix reverted and passed at the tagged commit. The wildcard IPv4 override passed with both Apple send paths in the trial. |
| `bbr3-probe-feedback` | `fix/bbr3-probe-feedback` (based on integration `535bd8840`, not on the upstream tag: the topics share the `read_into` stack because `stream-buffer-spans`' regression tests use row 1's `read_into`, and the BBR topics were cut from the same base) | End BBRv3 probe feedback once and clear stale sample/ACK-phase state: at the end of the feedback round clear `bw_probe_samples` and reset `ack_phase` to `Init`, including for application-limited samples and outside ProbeBW; the bandwidth filter advances conditionally. File: `noq-proto/src/congestion/bbr3/mod.rs`. | Related to upstream n0-computer/noq#819. Without it, stale probe feedback distorts later rounds. Prerequisite of `bbr3-probe-growth` and `bbr3-default`. Evidence: the cc-compare qualification on `investigate/bbr3-recovery` (report's original commit `8113467`). | `a63916257` (`-x` of `8113467`) / `786f7ccda` on `upgrade/noq-v1.4.0`; on `upgrade/noq-v1.5.0`: `e5acfd0c8` | carried (released in 1.4.1, `aster-noq-v1.4.1`); carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Carry with `bbr3-probe-growth`: the reset alone fails the existing tenfold bandwidth-recovery test (`probe_up_rediscovers_full_bw_after_10x_increase`). Three transition regressions: `probe_feedback_ends_and_advances_bandwidth_filter_only_once`, `probe_feedback_resets_outside_probe_bw_but_waits_for_round_start`, `probe_feedback_resets_even_when_sample_is_app_limited`. The source commit's subject is `experiment(bbr3): …`, kept for provenance. Drop when an upstream release fixes #819 equivalently. |
| `bbr3-probe-growth` | `fix/bbr3-probe-growth` (based on `a63916257`, prerequisite previous row) | Preserve packet-sized inflight growth while accounting ACK budgets in bytes: the ProbeUp inflight cap grows in SMSS steps, keeping the ACK remainder and the SMSS floor. File: `noq-proto/src/congestion/bbr3/mod.rs`. | Completes `bbr3-probe-feedback`; together they restore the tenfold bandwidth recovery. Report's original commit `1e0c42c`. | `910abb85c` (`-x` of `1e0c42c`) / `ae28c2bae` on `upgrade/noq-v1.4.0`; on `upgrade/noq-v1.5.0`: `307bb833a` | carried (released in 1.4.1, `aster-noq-v1.4.1`); carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Test packet steps (`probe_up_cap_grows_in_packet_steps_and_preserves_acked_remainder`) and the unchanged tenfold recovery target and round bound (`probe_up_rediscovers_full_bw_after_10x_increase`). Port together with the previous row. |
| `pacer-zero-delay` | `fix/pacer-zero-delay` (based on `noq-v1.4.0`) | `Pacer::delay_at_rate` never returns a zero delay: the shortfall is converted to whole nanoseconds rounded up with a floor of one, and tokens are earned with integer arithmetic so waiting the returned delay always covers the shortfall. File: `noq-proto/src/connection/pacing.rs`. | Found while adopting `bbr3-default`, not part of the cc-compare evaluation. At a controller-supplied rate (BBRv3) a shortfall worth under a nanosecond (a few bytes at multi-GB/s on a low-RTT path) truncated to a zero delay: the pacing timer fired at the same instant, earned nothing and re-armed. noq-proto's deterministic driver spins forever (`stream_gso`, `datagram_gso` hang with BBRv3); a real clock escapes only after time moves, spinning meanwhile. Upstream code (`64a7e4cb9`, #785), unfixed on upstream `main` when written. Prerequisite of `bbr3-default`. | `fcfe0994b` / `21d11b4b9` on `upgrade/noq-v1.4.0`; on `upgrade/noq-v1.5.0`: `dccf13a2b` | carried (released in 1.4.1, `aster-noq-v1.4.1`); carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Low conflict risk. Test `sub_nanosecond_deficit_at_high_rate_still_delays` (fails without the fix); `default_controller_completes_stream_transfer` (row `bbr3-default`) covers it end to end. Re-measured after this fix (`results/pacer-fix/report.md`): it does not account for BBRv3's higher sender CPU; keep it as a correctness fix. Drop when an upstream release never returns a zero rate-path delay. |
| `bbr3-default` | `fix/bbr3-default` (based on integration `21d11b4b9`, after `bbr3-probe-feedback`, `bbr3-probe-growth` and `pacer-zero-delay`) | `TransportConfig::default()` builds `congestion::Bbr3Config::default()` instead of CUBIC; CUBIC and NewReno stay selectable through `congestion_controller_factory`. noq-proto's deterministic test driver pins CUBIC via `tests::util::cubic_transport_config()`, because about thirty tests count datagrams, steps and ACK timing that assume an unpaced initial window. Files: `noq-proto/src/config/transport.rs`, `noq-proto/src/tests/{util,mod,proptests}.rs`. | Use the corrected controller across Iroh and Salvo: Iroh's default endpoint builder and Salvo's Noq listener both start from this configuration. Tradeoffs from the cc-compare qualification (measured on `535bd884` plus the two BBR fixes, before `pacer-zero-delay`): better goodput under independent random loss (1.93 → 17.07 Mbps at 1 %, 80 ms) and much lower deep-queue RPC p95 (537 → 83 ms); clean-link goodput 1–4 % lower; higher sender CPU (5.21 s vs 4.00 s median, Hetzner→OVH with GSO). Re-measured on 1.4.1 with `pacer-zero-delay`, the premium remains and is not the zero-delay spin (`results/pacer-fix/report.md`: 5.36 s vs 4.12 s with GSO, 5.71 s vs 5.60 s without), and it depends on workload and CPU governor (`results/batching-investigation/report.md`: 2.16 vs 1.07 CPU s per UDP GiB in performance mode). Pacer-batching prototypes saved at most 8.7 % cycles per GiB and were not adopted; the next candidate is incremental packet-history maintenance instead of per-ACK history walks; regressions under 1 % correlated reordering with 5 ms jitter (11.96 → 9.33 Mbps, p95 156 → 170 ms) and fq_codel/ECN (p95 91 → 148 ms; 104–114 CE marks per trial vs 21). ECN response and the reordering deficit remain open. | `31cdf75ac` / `cf212124f` on `upgrade/noq-v1.4.0`, released with the others as 1.4.1 at `13dcb5b7f`; on `upgrade/noq-v1.5.0`: `b3e9f34f9` | carried (released in 1.4.1, `aster-noq-v1.4.1`); carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Apply after both BBR fixes and `pacer-zero-delay`. Tests: `default_congestion_controller_is_bbr3`, `cubic_remains_selectable`, `default_controller_completes_stream_transfer`. On upstream test changes, new driver tests inherit CUBIC through the harness constructors; a test that builds `TransportConfig::default()` itself and counts packets needs `cubic_transport_config()`. Consumers: verify the selected controller (explicit `congestion_controller_factory` or `transport_config_tuner` overrides in Iroh, Salvo and Aster), and select a common controller explicitly when comparing backends. |
| `bbr3-incremental-history` | `bbr3-incremental-history` (based on integration `13dcb5b7f`, the 1.4.1 release it optimises) | Maintains BBRv3's per-space packet history incrementally: newly acknowledged packet numbers go into a reusable per-space vector; at ACK-batch end the previous batch's stale prefix is removed with `pop_front`, only the new records are marked, and only the expired prefix is aged. A per-space stale count bounds earlier stale records; when prefix removal does not account for it (reordered holes, loss removals), the existing linear `retain` runs, so heavily reordered traffic keeps the old linear compaction bound. No new per-packet fields; no pacer, controller-model, runtime or transport-parameter change. File: `noq-proto/src/congestion/bbr3/mod.rs`. | Cuts the BBRv3 sender CPU premium that `bbr3-default` brought to Iroh and Salvo. Headline numbers (six interleaved pairs, k2 → OVH, unlimited bulk plus a 1 KiB RPC every 50 ms, normalised per sender UDP GiB, 95 % paired bootstrap CIs): cycles −28.4 % (−20.4 to −35.7 %), CPU seconds −27.0 % (2.674 → 1.953), instructions −46.8 %; throughput −0.3 % (CI −1.2 to +0.3 %), RPC p95 −0.071 ms (CI −0.235 to +0.084); syscall and wakeup counts unchanged. The history `retain` cost falls from 0.5256 to 0.0007 CPU s/GiB, and history/ACK processing supplies 95 % of the saving. In the three blocks with matched CUBIC controls it removes 35.1 % (CI 16.7–45.7 %) of BBRv3's CPU premium over CUBIC (1.151 / 2.550 / 2.059 CPU s/GiB for CUBIC / 1.4.1 BBRv3 / this patch); it does not remove BBR's syscall and wakeup premium. Report: `bench/cc-compare/results/incremental-history/report.md` in the `bbr-incremental-history` worktree (local, with raw perf recordings; not published). | `57c19a744` / `b591a4994` on `upgrade/noq-v1.4.0`, released as 1.4.2 at `a3c70b7af`; on `upgrade/noq-v1.5.0`: `3472bc176` | carried (released in 1.4.2, `aster-noq-v1.4.2`); carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Low to medium conflict risk in `bbr3/mod.rs` packet-history bookkeeping; port after the BBR rows. Three tests check equivalence with the former full-scan algorithm over 400 batches in every packet-number space, wrapped queues, reordered ACKs, loss removals, the expiry boundary, duplicate-ACK bookkeeping, ACK before loss and delayed removal. Acknowledged and aged records keep the existing one-cleanup delay before removal. noq-proto 471, noq 39 (3 ignored), clippy and the scoped fmt check clean. |
| `adaptive-loss-thresholds` | `fix/adaptive-loss-thresholds` (based on integration `a3c70b7af`, the 1.4.2 release) | Per-path packet and time loss thresholds that rise on spurious loss. When a packet declared lost is acknowledged afterwards, the path's packet threshold rises to the observed reordering distance (capped at 256) and its time threshold steps 9/8, 5/4, 3/2, 2; both reset on persistent congestion and on path migration. Files: `noq-proto/src/connection/mod.rs`, `noq-proto/src/connection/paths.rs`, `noq-proto/src/connection/spaces.rs`, `noq-proto/src/tests/mod.rs`. | Under mild reordering (netem jitter) the fixed thresholds declared tens of thousands of packets lost and BBRv3 collapsed. Lima, 50 ms RTT ±1 ms: Aster node 17–22 Mbit/s before, 492–502 after (TCP 421–471); 20 ms ±0.2 ms: 295–513 before, 948–1054 after. Addresses the reordering deficit left open in row `bbr3-default`. | `3ba071bd9` / `1826c407e` on `upgrade/noq-v1.4.0`, released as 1.4.1001 at `379f73677` (first declared 1.4.3 at `de89867c9`, superseded); on `upgrade/noq-v1.5.0`: `627dce0c5` | carried (1.4.1001, `aster-noq-v1.4.1001` once tagged); carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Medium conflict risk in the loss-detection code in `connection/mod.rs` and the per-path state in `paths.rs`. Carry with `bbr3-note-loss`. Drop when an upstream release adapts its reordering thresholds on spurious loss. |
| `bbr3-note-loss` | `fix/adaptive-loss-thresholds` (same branch, second commit, based on integration `a3c70b7af`) | BBRv3 saves its undo state only at the first loss of a round (draft-ietf-ccwg-bbr `BBRNoteLoss`), instead of on every loss. File: `noq-proto/src/congestion/bbr3/mod.rs`. | Completes `adaptive-loss-thresholds`: the undo state that a spurious-loss recovery restores must be the one from before the round's first loss. Found in the same reordering investigation. | `e73810709` / `8c3257ad8` on `upgrade/noq-v1.4.0`, released as 1.4.1001 at `379f73677` (first declared 1.4.3 at `de89867c9`, superseded); on `upgrade/noq-v1.5.0`: `0679dddfb` | carried (1.4.1001, `aster-noq-v1.4.1001` once tagged); carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Low conflict risk, one file. Port after the BBR rows. Drop when an upstream release implements `BBRNoteLoss` equivalently. |
| `path-stats-min-rtt` | `fix/path-stats-min-rtt` (based on integration `a3c70b7af`) | Adds `PathStats::min_rtt`, the path's minimum observed RTT. Files: `noq-proto/src/connection/mod.rs`, `noq-proto/src/connection/stats.rs`, `noq-proto/src/tests/mod.rs`. | Consumed by iroh fork row 46 (`fix/select-path-by-min-rtt`): iroh's path selector compares min RTT instead of smoothed RTT, so a path's own bulk-transfer queue no longer makes a freshly validated sibling path look faster. | `bd717d1e1` / `33d4a6d89` on `upgrade/noq-v1.4.0`, released as 1.4.1001 at `379f73677` (first declared 1.4.3 at `de89867c9`, superseded); on `upgrade/noq-v1.5.0`: `c7d1d33b0` | carried (1.4.1001, `aster-noq-v1.4.1001` once tagged); carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Low conflict risk. A public-API addition on `PathStats`; iroh 1.4.2002 requires noq 1.4.1001 for it. |
| `handshake-local-address` | `fix/handshake-local-address` (based on `noq-v1.4.0`) | During the handshake, a packet from the same remote that arrives on another of our local IPs is accepted and the path takes that local IP. Before, it was dropped twice: `early_discard_packet` ("incorrect interface") and the handshake path check ("unexpected remote"). Test: `tests::server_local_address_moves_during_handshake` (fails without the fix). File: `noq-proto`. | On macOS a VPN that takes the routes (0.0.0.0/1 and 128.0.0.0/1) over Wi-Fi makes the kernel send from the tunnel address whatever source noq pins, so incoming handshakes timed out. Pairs with iroh fork row `route-match-ignores-local`. | `f651040c2` / `43f83f96e` on `upgrade/noq-v1.4.0`, released as 1.4.1002 at `4e193fb2d`; on `upgrade/noq-v1.5.0`: `7b3c33824` | carried (1.4.1002, `aster-noq-v1.4.1002` once tagged); carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Low conflict risk: handshake and endpoint packet-routing code only. Validation: `cargo test -p noq-proto -p noq -p noq-udp`: noq-proto 481 passed, noq 39 passed (3 ignored), noq-udp 9 passed (1 ignored), 0 failed. |
| `bbr3-ack-aggregation-bound` | `fix/bbr3-ack-aggregation-idle` (based on `noq-v1.4.0`) | BBRv3 resets `extra_acked_delivered` when it restarts from idle, and caps `extra_acked` at 100 ms of data at `max_bw`, both as Linux BBR does (`ack_epoch_acked` zeroed on `CA_EVENT_TX_START`; `bbr_extra_acked_max_us`). Tests: an app-limited stream stays within 10 BDP, and a flow acked every 300 ms keeps `extra_acked` at or under 100 ms of `max_bw`; each fails without its change. File: `noq-proto/src/congestion/bbr3/mod.rs`. | An app-limited sender that drains between bursts (video on a fast LAN) restarts from idle on almost every burst. The aggregation count carried across epochs, `extra_acked` sat at cwnd, and cwnd grew by every acked byte (639 MB in a real LAN run), so the flow took about 12 s to back off from a capacity drop. portal_desktop rig, LAN then a cut to 1 Mbit/s, 100 ms each way, 1 % loss: packets lost over the run 7,060 on 1.4.1002 against 180, sending within 1.5 times the pipe from the first second after the cut; LAN behaviour unchanged. | `1e0ddf3ba` / `f040da9f2` on `upgrade/noq-v1.4.0`, released as 1.4.1003 at `292f5c1ef`; on `upgrade/noq-v1.5.0`: `4a1c73d5e` | carried (1.4.1003, `aster-noq-v1.4.1003`); carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Low conflict risk, one file. Validation: `cargo test -p noq-proto -p noq -p noq-udp`: noq-proto 483 passed, noq 39 passed (3 ignored), noq-udp 9 passed (1 ignored), 0 failed. Still open and separate: under steady random loss on a window of about 20 packets, one loss per round exceeds `LOSS_THRESH` (2 %) and keeps cutting `inflight_longterm`. Drop when an upstream release bounds ack aggregation equivalently. On Noq 1.6.1001, `95ef0cef3` uses the upstream shared rounding helper in the test. Topic `fix/bbr3-test-math-helper-v1.6.0` is based on the assembled stack because it changes that earlier Aster test. |
| `bbr3-loss-threshold` | `feat/bbr3-loss-threshold` (based on `noq-v1.4.0`) | Adds `Bbr3Config::loss_threshold(f64)`, which sets BBR.LossThresh per controller factory; the default stays 2 %, as BBRv3 specifies, and values outside (0, 1) panic. `is_inflight_too_high` and `inflight_at_loss` read the configured value. Tests: 3 % loss over a round trips the default but not a configured 5 %; an out-of-range value panics. File: `noq-proto/src/congestion/bbr3/mod.rs`. | Under sustained random loss near 2 %, about a third of rate samples exceed the threshold, so bandwidth probes end almost at once and the long-term bound never climbs. portal_desktop runs real-time media over the Salvo fork on a radio-link test cell with 2 % loss; its host builds its own `Bbr3Config` and will read the threshold from a runtime flag, default 2 %. Deterministic sim (local branch `investigate/bbr3-loss-2pct`, `10d5afc69`; 5 Mbit/s, 100 ms RTT, 2 % Bernoulli loss): 3.59 Mbit/s at 2 % against 4.26 at 5 %; a 0.25 BDP drop-tail queue with no random loss still reaches link rate with 0.18-0.35 % loss. | `d8f995208` / `94bf20c1c` on `upgrade/noq-v1.4.0`, released as 1.4.1004 at `975b8c8c9`; on `upgrade/noq-v1.5.0`: `7e95ad430` | carried (1.4.1004, `aster-noq-v1.4.1004`); carried onto `upgrade/noq-v1.5.0` (1.5.1001, `aster-noq-v1.5.1001`) | Low conflict risk, one file; on the upgrade branch only the test-module tail conflicted with later tests. Validation: `cargo test -p noq-proto -p noq -p noq-udp`: noq-proto 485 passed, noq 39 passed (3 ignored), noq-udp 9 passed (1 ignored), 0 failed; clippy `-D warnings` clean on noq-proto. Drop when an upstream release makes BBR.LossThresh configurable. |
| `retry-tag-backend` | `fix/retry-tag-provider` (based on `noq-v1.7.0`; topic commit `5d19abb85`) | The RFC 9001 §5.8 Retry integrity tag is computed with the crate's linked crypto backend (`ring` or `aws-lc-rs`, chosen the way `ring_like` chooses) instead of RustCrypto `aes-gcm`. rustls exposes no way to build a 16-byte packet key from raw bytes, so the rustls provider object itself cannot be used for the fixed Retry key. `aes-gcm` becomes an opt-in feature for rustls builds with neither backend; a rustls build with none of the three is a compile error naming them. Files: `noq-proto/Cargo.toml`, `noq-proto/src/crypto.rs`, `noq-proto/src/crypto/rustls.rs`. | Removes a second, non-provider AES-GCM implementation from every Aster build (FIPS inventory): Aster's lock drops `aes-gcm` 0.11, `aes`, `ctr`, `ghash` and `polyval`. | `5d19abb85` / `273667c24` on `upgrade/noq-v1.7.0` | carried (1.7.1002, `aster-noq-v1.7.1002`) | Low conflict risk: one function family in `crypto/rustls.rs` and the feature lines. Validation: noq-proto 475 passed on both `rustls,aws-lc-rs` and `rustls,ring`; the RFC 9001 Appendix A.4 test fails when the sealed associated data is changed (`stateless_retry` and `retry_token_expired` fail too) and when verify accepts any tag; workspace suite at `7f499557a`: 584 passed, 0 failed; library Clippy clean for rustls with `aes-gcm`. `--all-targets` Clippy fails for a rustls build without a backend, which is already so at `noq-v1.7.0` (the tests need a backend). Drop when an upstream release computes the Retry tag without a second AES-GCM implementation. |
| `bbr3-renew-app-limited-marker` | `fix/bbr3-renew-app-limited-marker` (based on the assembled Noq 1.7.1002 stack, `7f499557a`) | Renew the application-limited marker when an ACK expires the old marker and the sender is still application-limited. | Stand-in for upstream [n0-computer/noq#852](https://github.com/n0-computer/noq/issues/852). Sparse request/response traffic could otherwise establish a false bandwidth plateau and throttle the next bulk response. | `0433f462d` + `dfd78ffac` / `0c11bbdfe` + `9b43192da` on `upgrade/noq-v1.7.0`, both cherry-picked with `-x` | carried (1.7.1003, `aster-noq-v1.7.1003`) | Four named callback and QUIC regressions passed from a clean integration target on 2026-12-15. The simulated 1 MiB response after 25 small echoes dropped from 1,225 ms to 153 ms with zero loss. Upstream work `b9756a222` and `4b246b244` separates starvation notification and ACK expiry. Drop this backport once a new base has equivalent behavior and the regressions pass. |
| `bbr3-ack-sampling` | `fix/bbr3-ack-sampling` (based on assembled `9b43192da`, after `bbr3-renew-app-limited-marker`) | Update BBR once per complete ACK using rate, timing and the application-limited flag from one sample. Keep loss feedback on its own packet and finish Retry’s inferred ACK. | Stand-in for [moq-dev/noq#4](https://github.com/moq-dev/noq/pull/4), carried on the upstream Noq BBR branch as `efcb5c3cb` with independent loss sampling in `772477ba3`. The preceding release could pair the current packet’s flag with the previous sample’s delivery rate. | `c3fcd499a` / `b363c2e1a` on `upgrade/noq-v1.7.0` (cherry-picked with `-x`) | carried (1.7.1003, `aster-noq-v1.7.1003`) | Three production callback regressions fail on `9b43192da` and pass at 1.7.1003. They cover single and grouped ACKs, invalid sampling intervals and exactly-once window growth. Drop the backport when the new base passes those regressions and the QUIC recovery and Retry tests. |
| `bbr3-probe-rtt-app-limited` | On the assembled 1.7.1003 stack | Mark the connection app-limited for all of PROBE_RTT, as the BBRv3 draft says. | Without it, samples taken while the window is held down count as the path's real rate. | `6b70e8074` on `upgrade/noq-v1.7.0` | carried (1.7.1004, `aster-noq-v1.7.1004`) | Conformance to the draft. Drop it when upstream marks PROBE_RTT. |
| `stream-window-growth` | On the assembled 1.7.1003 stack | A stream starts with a receive window of at most 1.25 MB, which grows to the configured one while the stream is read. Together, streams grow by at most half of the connection window. Windows do not shrink. | Four streams that nobody read used up the connection window at Aster's defaults and stopped every other stream. | `db8a51b09`, `ad4377b59`, `a32bb03f7` on `upgrade/noq-v1.7.0` | carried (1.7.1004, `aster-noq-v1.7.1004`) | By the arithmetic, unread streams still fill a 64 MiB connection window at about 53, or about 26 once the growth is used up. |

Bookkeeping and documentation commits (not needed at runtime):

| Commits | Files | Purpose | Status |
|---|---|---|---|
| `0f797670a`, `f303f21fd`, `485a71caa`, `617899fe7` | `README.md`, `.gitignore`, transient roadmap files | Added, then moved, internal FFI/perf/security roadmap docs under an ignored `docs/aster/`. Net committed effect: fork README context and `docs/aster/` ignored. | Not on `upgrade/noq-v1.3.0` or `upgrade/noq-v1.4.0`. Optional; if carried forward, keep only committed fork context and the `.gitignore` entry, and keep internal roadmaps untracked. Superseded by the `main` README preamble under the current model. |

### Upstreamed or dropped

| Patch | Topic branch | Commits (topic / upgrade) | Status | When and how |
|---|---|---|---|---|
| Row 33: the transport-error path in the drive loop sets `connection_close_pending`, so an error-driven close (an ALPN rejection of a ClientHello split across Initials) is transmitted. | `fix/alpn-reject-close` | `9340053bc` on `upgrade/noq-v1.6.0` | Absorbed by upstream noq 1.7.0 | Upstream #943 (`e31761454`) schedules the close for a packet error on the handshake's unvalidated path while the Initial keys exist. With our change reverted on 1.7.0 every test still passes, including upstream's `alpn_mismatch_*two_packet_hello*` tests and our split-ClientHello witnesses; with #943's predicate also reverted, six of them fail. Dropped on 1.7.1001, and its witnesses with it (upstream's tests cover the same cases, including the lost close). Aster's `node_start` FFI suite, which first exposed the hang, passes on 1.7.1001. |
| Row 34: a closed handshake answers the client's Initial retransmissions on the unvalidated handshake path within the anti-amplification limit. | `test/split-clienthello-close` | `b148f2cc8` (fix) and `36465beb4`, `94d26caa9`, `569c577a8` (witnesses) on `upgrade/noq-v1.6.0` | Absorbed by upstream noq 1.7.0 | Upstream #943 is the same predicate (`validated || has_keys(Initial)`) in the same place. Dropped on 1.7.1001. |
| `stream-buffer-spans` (code): coalesce adjacent receive buffers under chunk pressure and preserve unread lower offsets when compacting after unordered high-offset reads. File: `noq-proto/src/connection/assembler.rs`. | `fix/stream-buffer-compaction` (based on integration `535bd8840`); regression-tests-only re-cut `fix/stream-buffer-compaction-v1.5.0` (`900d13eda`, based on `noq-v1.5.0`) | `69a1df075` + `3ae189bba` / `f5e70a515` + `bde811195` on `upgrade/noq-v1.4.0`; tests only `a056da8db` on `upgrade/noq-v1.5.0` (`-x` of `900d13eda`) | upstreamed (code); regression tests kept | Absorbed in `noq-v1.5.0` by upstream PRs n0-computer/noq#866 (coalesce contiguous chunks during defragment) and #867 (keep unread data when compacting an unordered stream). With our `coalesce_contiguous` call removed, all 40 assembler tests pass, including the four regression tests this patch added (`contiguous_packets_behind_one_gap_survive_chunk_pressure`, `compacted_large_span_does_not_hide_excess_gaps`, `chunk_pressure_preserves_multiple_runs_and_retransmits`, `unordered_chunk_pressure_preserves_offsets_below_bytes_read`). The 1.5.0 line therefore carries one tests-only commit (120 lines added to `assembler.rs`, no production code) and none of the two code commits. Do not reapply the code. |
| Windows UDP busy-loop root cause: `UdpSocketState::new` disables `SIO_UDP_CONNRESET` (`WSAIoctl(…, FALSE)`) so a Windows UDP socket stops failing `recv` with `WSAECONNRESET` (os error 10054) after an ICMP "port unreachable". This caused the Aster/iroh endpoint busy-loop (~120% CPU plus a log flood of `recv error … os error 10054`) when a peer or candidate became unreachable mid-session. | `fix/windows-busy-loop` (based on `noq-v1.0.0`) | `2678dcd69` / `d8daa2b18` (on the 1.0.0 upgrade branch; released as the hand-rolled `-p1`) | upstreamed | Absorbed in `noq-v1.0.1` (2026-07-02) by upstream PR n0-computer/noq#707, filed from Aster's issue #737. Upstream disables both `SIO_UDP_CONNRESET` and `SIO_UDP_NETRESET`, a superset of the Aster patch, so the patch was dropped from the stack in the 1.0.1 wave. |

### Closed security-review branches

These topic branches came from an April 2026 security review. The fixes from that review that held up were merged upstream, so these branches are not carried on the upgrade branch. They are kept for reference.

| Branch |
|---|
| `fix/ack-delay-shift-overflow` |
| `fix/ack-range-dos-and-pn-panic` |

## Porting to a new upstream release

noq is ported first: the iroh fork's `[patch.crates-io]` (iroh row 3) and the `poll_driver` re-export (iroh row 4) depend on it, and the satellite forks (iroh-blobs, iroh-docs, iroh-gossip, iroh-util) pin noq by revision in their own patch blocks. Full order across the iroh family:

1. Port the noq patches (this repository).
2. Port the iroh patches that depend on the noq fork.
3. Port iroh-blobs, iroh-docs and iroh-gossip (and iroh-util), including their dependency patch blocks. Because those blocks reference other forks by revision, re-pin in dependency order: noq → iroh → iroh-blobs → iroh-docs / iroh-gossip.
4. Reapply optional docs/`.gitignore` patches where useful.
5. Update the root `[patch.crates-io]` revs in the Aster repository to the new fork commits.
6. Update `iroh-fork-manifest.toml` in the Aster repository (the only copy), and this ledger's Current release section on `main` (merge upstream `main` first).

Before touching branches:

1. Read the upstream release notes and changelog for the target tag.
2. Inspect the upstream range from the previous base to the target, e.g. `git log --oneline noq-v1.0.0-rc.0..noq-v1.0.0-rc.1` and `git diff --stat` over the same range.
3. For each patch above decide: keep, drop because upstream absorbed it, or rewrite because the APIs it touches changed. Check rows `eos` and 31 against upstream #794 and #437.

Port:

```bash
git fetch --all --tags --prune
git push origin <upstream-tag>              # mirror the upstream tag (e.g. noq-v1.4.0) to the forge
git switch -c upgrade/noq-v<upstream version> <upstream-tag>
# cherry-pick from the current upgrade branch, which carries the lint and test fixes
git cherry-pick -x f614cd043 d378ece18 c80473141 72c1d777a 5c77621f1 5da9ef194
git cherry-pick -x 7dcc5579c          # row eos, unless upstream fixed #794
git cherry-pick -x 4fe94b847 4be718e40 b392ac5a4  # row 31, unless upstream fixed #437
git cherry-pick -x 535bd8840          # row 1, empty-buffer fix
git cherry-pick -x 786f7ccda ae28c2bae  # bbr3-probe-feedback, bbr3-probe-growth (keep together)
git cherry-pick -x f5e70a515 bde811195  # stream-buffer-spans
git cherry-pick -x 21d11b4b9 cf212124f  # pacer-zero-delay, then bbr3-default
git cherry-pick -x b591a4994          # bbr3-incremental-history
git cherry-pick -x 1826c407e 8c3257ad8  # adaptive-loss-thresholds, bbr3-note-loss
git cherry-pick -x 33d4a6d89          # path-stats-min-rtt
git cherry-pick -x dd9c07514          # fmt; or re-run cargo fmt over the patch files only
# commits that already carry -x lines naming published commits: replay them as they
# are; do not add another -x that would name an unpublished trial commit
# version bump, only if the version rule requires it (Aster's registry has already
# served <upstream version> or higher in the series): set noq, noq-udp and noq-proto
# to the next patch above Aster's highest published, then
git commit -am "chore: release <published version>"
git push origin upgrade/noq-v<upstream version>
# do not tag yet: tag after the consumer trial (below)
```

Prefer `cherry-pick -x` for provenance. If a patch no longer applies, use the "What" and "Conflict or porting notes" columns above as the specification and reimplement. Published `upgrade/*` branches and tags are never rewritten; a failed attempt is superseded by new commits and a new version.

An Aster-only fix on the current base is a topic branch based on the upstream release tag (or on the commit of the patch it builds on, as `fix/read-into-empty-buffer` is based on `b392ac5a4`), cherry-picked `-x` onto the current upgrade branch, followed by a version-bump commit to the next patch above Aster's highest published version (the release commits for 1.3.1 and 1.3.2 followed rows `eos` and 31). A re-pin without a code change is a commit on the current upgrade branch with no version bump, tagged `aster-noq-v<current version>-p<n>` after the consumer trial.

Validate in this repository:

```bash
# fmt only the files the patches touch; upstream-only files are left as upstream formatted them.
# Expect no output (rustfmt follows `mod` declarations, so filter cargo fmt's report instead):
cargo fmt --all --check 2>/dev/null | grep '^Diff in' |
  grep -F -f <(git diff --name-only --diff-filter=d <upstream-tag> -- '*.rs')
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p noq-proto -p noq -p noq-udp    # the suite Aster's fork_compat gate runs (with --locked)
```

Then, in the iroh fork, re-pin noq (iroh row 3), run iroh's suite, and re-pin the satellites. Whenever noq moves, re-pin the iroh-docs fork's own `[patch.crates-io]` to the same revisions and run its full suite (`cargo test --all-features`, 118 tests including `tests/sync.rs`): iroh-docs exercises the whole stack together, and it is what caught row `eos`.

Gotcha when re-pinning a satellite: `cargo update -p iroh` alone can keep crates.io iroh and report the patches as unused. `cargo update -p iroh --precise <version>` (or temporarily requiring the exact version and running `cargo update -p <crate>`) moves the transitive dependencies.

Aster validation after updating pins, from the Aster repository root:

```bash
cargo fmt --check
cargo clippy --manifest-path bindings/python/rust/Cargo.toml -- -D warnings
cargo test -p aster_transport_core
cargo test -p aster --all-features
uv run maturin develop -m bindings/python/rust/Cargo.toml
uv run pytest tests/python/ -v --timeout=30
```

At minimum verify the frame-read paths that use `CoreRecvStream::read_exact_into` and the FFI/PyO3 fast paths: they are the main consumers of row 1.

Tag only after the Aster consumer trial passes against these exact commits (tags cannot be moved), then record the release:

```bash
git tag -a aster-noq-v<published version> -m "Aster noq v<published version>" <release commit>
git push origin aster-noq-v<published version>
# re-pin only: git tag -a aster-noq-v<current version>-p<n> -m "..." <re-pin commit>
```

Update `iroh-fork-manifest.toml` in the Aster repository (the only copy), and this ledger's Current release section on `main` (merge upstream `main` first).

Local checkouts: downstream workspaces that use `[patch.crates-io]` path overrides into a local checkout of this fork (for example portal-sync) build whatever is checked out, not the pinned rev. After publishing, switch the local checkout to the released tag (`git switch --detach aster-noq-v<version>`), check `git status --short --branch` and `git tag --points-at HEAD`, and run at least one path-override consumer check (for example `cargo check --locked -p portal-cas` in portal-sync).

Before the current branch model, fork `main` mirrored upstream `main` and was reset to it on each port (`git reset --hard upstream/main`, `git push origin main --force-with-lease`, the only place a forced push was allowed). Under the current model `main` is upstream `main` plus one commit (README preamble and this ledger), refreshed with `git merge upstream/main`, and is never reset or force-pushed.

## History

### 1.7.1004 (2027-01-01), current tag

`cc9635298` on `upgrade/noq-v1.7.0`: 1.7.1003 plus `bbr3-probe-rtt-app-limited` (`6b70e8074`), `stream-window-growth` (`db8a51b09`, `ad4377b59`, `a32bb03f7`) and the release commit. `cargo test --locked --workspace --exclude fuzz` at this commit: 604 passed, 0 failed on Linux; 600 passed, 0 failed on Windows. Not in the registry until the next Aster release.

### 1.7.1003 (2026-12-15)

`71a6469cd` on `upgrade/noq-v1.7.0`: 1.7.1002 plus `bbr3-renew-app-limited-marker` (`0c11bbdfe`, `9b43192da`), `bbr3-ack-sampling` (`b363c2e1a`) and the release commit. The locked optimized build passed for `noq`, `noq-proto` and `noq-udp`. The locked suite passed 591 tests with six ignored, including all seven marker and ACK-sampling regressions. Scoped formatting and protocol Clippy with warnings denied passed. Released with an iroh re-pin (1.7.1001-p2), the satellite re-pins (iroh-util `-p12`, iroh-gossip `-p10`, iroh-blobs `-p5`, iroh-docs `-p5`) and Salvo 1.3.1003.

### 1.7.1002 (2026-12-14)

`7f499557a` on `upgrade/noq-v1.7.0`: 1.7.1001 plus `retry-tag-backend` (`273667c24`) and the release commit. noq-proto 475 passed on both `rustls,aws-lc-rs` and `rustls,ring`; workspace suite 584 passed, 0 failed. The Retry integrity tag no longer needs RustCrypto `aes-gcm`, so Aster's lock drops it and four helper crates. Released with an iroh re-pin (1.7.1001-p1), the satellite re-pins and Salvo 1.3.1002.

### 1.7.1001 (2026-12-14)

`048b53eef` on `upgrade/noq-v1.7.0`: upstream noq-v1.7.0 plus every 1.6 patch except rows 33 and 34 (absorbed by #943), a fmt commit over the patch files, and the release commit. noq-proto 525, noq and noq-udp green: 584 passed, 0 failed; workspace Clippy clean on macOS 15.5. The scoped fmt check reports only `noq-proto/src/config/transport.rs`, which is unformatted at the upstream tag. Released with iroh 1.7.1001 and Salvo 1.3.1001.

### 1.6.1002 (2026-12-10)

`ce683fc17` on `upgrade/noq-v1.6.0`: row 34 and row 33's two witnesses, then a release commit. noq-proto 519 + 3 doctests, noq/noq-udp green, 0 failed. Consumers re-pin with Aster's post-quantum key exchange wave (iroh 1.6.1002, Salvo 1.2.2009, the four satellites).

### 1.6.1001 (2026-12-05)

New upstream base plus the carried patch stack. The adaptive loss thresholds port uses the upstream map range API (topic `fix/adaptive-loss-thresholds-v1.6.0`, `569abf969`). The Apple IPv4 binding fix and the BBR test update are recorded above. The locked Noq/proto/UDP suites and workspace Clippy passed on macOS 15.5.

### 1.5.1003 (2026-12-03)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `noq-v1.5.0` (`c7b87d584`) | `aster-noq-v1.5.1003` | `c61de27d93256fff66c12918acabdb18f64391dc` | `upgrade/noq-v1.5.0` |

- **1.5.1003** (`c61de27d9`): row `fix/alpn-reject-close` (`69105af62`), then a release commit. Error-driven connection closes are transmitted like API closes; a ClientHello split across Initial packets (the aws-lc-rs hybrid keyshare) now fails the dial fast with the ALPN rejection instead of hanging until timeout. noq-proto 498 + 3, noq/noq-udp 555 total, 0 failed. Consumers re-pin: iroh `aster-iroh-v1.5.1003-p1`, Salvo 1.2.2005, the four satellites.

### 1.5.1002 (2026-12-03)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `noq-v1.5.0` (`c7b87d584`) | `aster-noq-v1.5.1002` | `1c5f80cf6761a9210c60942f6d996a7eae351cee` | `upgrade/noq-v1.5.0` |

- **1.5.1002** (`1c5f80cf`): row `defaults-aws-lc` (`a9e1fd929`), then a release commit. The 2026-12-03 ring-removal wave (FIPS D4): defaults move from ring to aws-lc-rs; no source behaviour change. noq-proto 497, noq 41 (3 ignored), noq-udp 3 + 9, doctests 1 + 3, 0 failed. iroh 1.5.1003 and Salvo 1.2.2003 move in the same wave; the satellites re-pin.

### 1.5.1001 (2026-11-24)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `noq-v1.5.0` (`c7b87d584`) | `aster-noq-v1.5.1001` | `819373fafcd4a21aaf5a81352224218caa462b44` | `upgrade/noq-v1.5.0` |

- **1.5.1001** (`819373faf`): full port onto `noq-v1.5.0` (24 patch commits plus a release commit), the 2026-11-24 fork-pin wave (noq/iroh 1.5.0, Salvo 1.2.1, Fory 1.7.8). Upstream range `noq-v1.4.0..noq-v1.5.0` (22 commits): stream affinity (`SendStream::set_affinity`), `send_fairness` deprecated and unfair scheduling removed (#835; Aster keeps `transport_send_fairness` as a documented no-op), per-path key-update boundary (#869), unordered-stream compaction fixes (#866, #867), UDP receive-error handling (#884), tokio bump for RUSTSEC-2026-0386. No BBR, pacer, loss-detection or handshake-address change upstream.
- **Absorbed:** `stream-buffer-spans` (#866, #867); only the four regression tests stay (`a056da8db`). Moved to "Upstreamed or dropped".
- **Conflict:** row 31 only (`packet_crypto.rs` imports, see the row). Every other patch applied cleanly. The 1.4.0-era fmt and no_std commits were picked from their published commits.
- **Validation** (clean worktree, scratch target): `cargo clippy --workspace --all-targets -- -D warnings` passes; `cargo test -p noq-proto -p noq -p noq-udp`: 554 passed, 0 failed, 6 ignored (noq 41, noq-proto 497, noq-udp 3 + 9, doctests 1 + 3), the same as the trial; scoped fmt check reports the two pre-existing upstream hunks only. Consumers: iroh `1.5.1001` (`b010df8a`), Salvo 1.2.2001 re-pinned in the same release (S11 and `h3-quinn` 0.0.11005 name this noq), the satellites re-pinned. Mixed-version smoke test (1.4 against 1.5 nodes: QUIC and Aster-framed RPC, blob fetch, gossip, docs sync, both directions) passed.
- **Note, ledger drift fixed in this edit:** the bootstrap pin block named 1.4.1003's commit although 1.4.1004 was pinned, and the "upgrade stack" header said the registry had never served 1.4.0 while it serves up to 1.4.2 and 1.4.1004; both are corrected above.

### 1.4.1004 (2026-11-16)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `noq-v1.4.0` (`34f75c49f`) | `aster-noq-v1.4.1004` | `975b8c8c99010684447a552afb83d194d8532908` | `upgrade/noq-v1.4.0` |

- **1.4.1004** (`975b8c8c9`): row `bbr3-loss-threshold` (`94bf20c1c`), then a release commit. The "bbr3-loss-threshold" wave: `Bbr3Config::loss_threshold` lets a host raise BBR.LossThresh for one controller factory; the default stays 2 %. noq-proto 485, noq 39 (3 ignored), noq-udp 9 (1 ignored), 0 failed. Salvo re-pins to it (1.0.2005); iroh and its satellites require noq by caret and are unchanged.

### 1.4.1003 (2026-11-14)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `noq-v1.4.0` (`34f75c49f`) | `aster-noq-v1.4.1003` | `292f5c1ef036f892f6bd5995b4f75b8a1e9d288f` | `upgrade/noq-v1.4.0` |

- **1.4.1003** (`292f5c1ef`): row `bbr3-ack-aggregation-bound` (`f040da9f2`), then a release commit. The "bbr3-ack-aggregation" wave: an app-limited flow no longer grows cwnd by every acked byte, so it backs off within about a second of a capacity drop. noq-proto 483, noq 39 (3 ignored), noq-udp 9 (1 ignored), 0 failed. Salvo re-pins to it (1.0.2004); iroh and its satellites require noq by caret and are unchanged.

### 1.4.1002 (2026-11-10)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `noq-v1.4.0` (`34f75c49f`) | `aster-noq-v1.4.1002` | `4e193fb2dc2cce206c4cd24b37b16263657bf5da` | `upgrade/noq-v1.4.0` |

- **1.4.1002** (`4e193fb2d`): row `handshake-local-address` (`43f83f96e`), then a release commit. The "vpn-paths" wave: on macOS a VPN that takes the routes over Wi-Fi makes the kernel send from the tunnel address whatever source noq pins; noq dropped the incoming handshake, which timed out. The iroh fork's `route-match-ignores-local` fixes the other half (a path opened and closed thousands of times a second). noq-proto 481, noq 39 (3 ignored), noq-udp 9 (1 ignored), 0 failed. iroh, iroh-util, iroh-gossip, iroh-blobs, iroh-docs and Salvo re-pin to it; see their ledgers.

### 1.4.1001 (2026-10-28)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `noq-v1.4.0` (`34f75c49f`) | `aster-noq-v1.4.1001` | `379f73677c057908b7e43a40466e38d2bbe75630` | `upgrade/noq-v1.4.0` |

- **1.4.1001** (`379f73677`): rows `adaptive-loss-thresholds`, `bbr3-note-loss` and `path-stats-min-rtt`, then a release commit. `de89867c9` first declared these as 1.4.3, the next free version under the old rule; the owner's fork version rule (option E) puts the first release on upstream 1.4.0 at 1.4.1001, so 1.4.3 was superseded by `379f73677` before any publication or tag (code identical, versions only). The iroh fork requires it (iroh row 46); the satellites and Salvo keep their caret requirements and need no republication.

### 1.4.1 and 1.4.2 (2026-10-22)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `noq-v1.4.0` (`34f75c49f`) | `aster-noq-v1.4.2` | `a3c70b7afe459cbf01122928f4f90d72063ab972` | `upgrade/noq-v1.4.0` |
| `noq-v1.4.0` (`34f75c49f`) | `aster-noq-v1.4.1` | `13dcb5b7f60240d729580014356fca6ab7f18ce3` | `upgrade/noq-v1.4.0` |

- **1.4.1** (`13dcb5b7f`): rows `bbr3-probe-feedback`, `bbr3-probe-growth`, `stream-buffer-spans`, `pacer-zero-delay` and `bbr3-default`, then a release commit (the registry already served 1.4.0). noq-proto 468, noq 39 (3 ignored), noq-udp 1, integration 9 (1 ignored), doctests 4; clippy and the scoped fmt check clean. The iroh family and Salvo 1.0.6 re-pinned to it.
- **1.4.2** (`a3c70b7af`): row `bbr3-incremental-history`, then a release commit. 1.4.1 was tagged and pinned but never published, so the version rule's "next patch above the highest served" (1.4.1) was already allocated; 1.4.2 is the next free version. Validation (macOS, 2026-10-22, `--locked`): noq-proto 471, noq 39 (3 ignored), noq-udp 1, integration 9 (1 ignored), doctests 4; clippy `--workspace --all-targets -D warnings` clean; the scoped fmt check reports only upstream's import order in `noq-proto/src/config/transport.rs`, unchanged since `noq-v1.4.0`. iroh, iroh-util, iroh-gossip, iroh-blobs, iroh-docs and Salvo re-pin to it (`-p<n>` tags); see their ledgers.

### 1.4.0 wave (2026-10-21)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `noq-v1.4.0` (`34f75c49f`) | `aster-noq-v1.4.0` | `535bd88409193ae577f445a3207351bb83525f4e` | `upgrade/noq-v1.4.0` |

- Upstream released `noq-v1.4.0` (2026-10-20), required by iroh 1.4.0. The fork was re-ported onto it as `upgrade/noq-v1.4.0`; every carried row still applies (upstream fixed neither #794 nor #437). Published as 1.4.0, the upstream version, since Aster's registry has never served it; no release commit.
- **Row 1** was rewritten onto upstream's `VecDeque` assembler (#823) and **row 31** merged with upstream's new `retire_cids()`; both were reviewed independently and found sound. `b392ac5a4` fixes row 31's imports for no_std `noq-proto`.
- **New: empty-buffer `read_into`** (row 1, `fix/read-into-empty-buffer` @ `e138284e8`, based on `b392ac5a4` because it fixes the ported row 1): `Chunks::read_into` returns `Ok(0)` for an empty buffer and leaves the stream unchanged. Test `read_into_empty_buffer_is_a_no_op`.
- **fmt:** the fmt commits (`c80473141`, `dd9c07514`) are limited to files the patches change. Upstream `noq-v1.4.0` is not rustfmt-clean under our toolchain, so `cargo fmt --all --check` fails on upstream-only files; the fmt check is scoped to the patch files.
- Validation (macOS, 2026-10-21): clippy clean; noq lib 39 passed (3 ignored), noq-proto 456, noq-udp 9 (1 ignored), integration 1 + 1 (1 ignored), doctests 3. Aster consumer: `cargo check --workspace --all-targets` and preflight green; the full suites run in the release candidate.

### 1.3.0 wave (2026-10-03 onward)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `noq-v1.3.0` (`c1f411562`) | `aster-noq-v1.3.2` | `e75f3a5550feae0f40df0ffde8bf438f213a5156` | `upgrade/noq-v1.3.0` |

- Stack on `upgrade/noq-v1.3.0`: `cd67e998d` (row 1), `6cfa2568a` (row 2), `b2711a973` (fmt), `c15dc5544` (lints), `30c50860c` (row 2), `67c136445` (tests), `5d67f7195` (row `eos`), `867a3a9a3` (release 1.3.1), `f4ae698fc` + `2c65fd452` (row 31), `e75f3a555` (release 1.3.2).

- Upstream released `noq-v1.3.0`. The fork was re-ported onto it as `upgrade/noq-v1.3.0` (base `c1f411562`), validated, tagged `aster-noq-v1.3.0` and pushed to Forgejo. Fork `main` was fast-forwarded to upstream `main` (`5af2505d9`, no force) and the upstream `noq-v1.3.0` tag was mirrored to Forgejo.
- **Conflict:** the fmt fixup (`84a8df77a`) conflicted in `noq-proto/src/connection/state.rs` because upstream added `use crate::shared::EndpointEventInner;` beside the import the fixup rewraps. Resolved in the cherry-pick itself (no fixup commit): keep the new upstream import and the rustfmt-wrapped `use crate::{ApplicationClose, …};` block. The other three noq patches applied clean.
- **poll_driver had two real defects**, found by its first end-to-end test (`30c50860c`): `flush_transmits` asked `poll_transmit` for up to 64 datagrams but sent the GSO batch with one plain `send_to`, so the peer got one oversized datagram and dropped the trailing packets (a 256 KiB transfer stalled at ~2 KB); and `StreamEvent::Opened` was discarded with no way to accept a remote stream, so a server could never discover a peer-opened stream (`noq-proto` announces its first data only through `Opened`). Fixed by sending each GSO segment as its own datagram and adding `PollEvent::StreamOpened` + `PollDriver::accept_stream`.
- New tests `67c136445` (row 1 and row 2 entries above).
- Validation (macOS, rust 1.96; patchbay tests are Linux-only and were not run): `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test -p noq-proto` 430 + 3 passed; `cargo test -p noq` 36 passed / 3 ignored (lib) plus doc and integration targets green.
- **Same day: noq 1.3.1** (`867a3a9a3`, tag `aster-noq-v1.3.1`). Re-pinning the satellites exposed the upstream #794 regression (row `eos`). iroh `1974e958` (tag `aster-iroh-v1.3.0-p1`) only re-pins noq, so iroh stayed 1.3.0; its `noq = "1.3.0"` requirement admits 1.3.1. The satellites' own patch blocks were moved to noq `867a3a9a` (lock and pin changes only). iroh-blobs also has an intermediate `aster-iroh-blobs-v0.103.5-p1` (`712ce693`) on noq 1.3.0, superseded the same day; do not pin it. Validation: noq lib 37 (3 ignored) including `read_to_end_after_end_of_stream_is_empty`, clippy `-D warnings`; iroh clippy and lib tests 124 single-threaded; iroh-blobs 133, iroh-docs 118 (sync 27/27 twice) and iroh-gossip 25, each clippy clean.
- **noq 1.3.2** (`e75f3a555`, tag `aster-noq-v1.3.2`): row 31, the stateless-reset fix from the 2026-10-15 restart/reconnect investigation, released together with iroh 1.3.2 (deterministic reset key). iroh-docs 0.101.5-p2 (2026-10-16) and iroh-gossip 0.101.1-p1 / iroh-util 0.6.3-p1 (2026-10-18) re-pinned their own patch blocks to noq `e75f3a55`.

### 1.0.1 wave (2026-07-02)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `noq-v1.0.1` | `aster-noq-v1.0.1` | `c84091f4c1d62f3c9025e40014fc2db59f239ffc` | `upgrade/noq-v1.0.1` |

- `noq-v1.0.1` absorbed the Windows UDP busy-loop fix (upstream PR n0-computer/noq#707, from Aster issue #737), so the Aster patch was dropped (see Upstreamed or dropped).
- Carried: `read_into` and `poll_driver` (cherry-picked clean), the fmt fixup, and new commit `c84091f4c` fixing rust 1.96 clippy lints on the patch code. Future ports should cherry-pick the versions of these patches from the latest upgrade branch, which include the lint fixes.
- The iroh fork's patch block pinned noq at `c84091f4c`.
- On 2026-08-13 the iroh-family forks' own `[patch.crates-io]` blocks, which had named the GitHub mirror at the 1.0.0-wave noq (`ddb8829d`), were swept to Forgejo at this wave's revisions, in dependency order noq → iroh → iroh-blobs → iroh-docs / iroh-gossip.
- Validation: fmt, clippy (`-D warnings`, `--all-features --tests`), noq-proto 385 and noq 35 tests; then downstream `aster_transport_core` (242) and `aster --all-features` (94) Rust tests, PyO3 clippy clean, `maturin develop` and 1117 Python tests.
- Local checkout for path-override consumers at the end of the cycle: `aster-noq-v1.0.1`.

### Windows UDP busy-loop fix (2026-07-01)

- Fixed the endpoint busy-loop (~120% CPU plus log flood, `recv error … os error 10054`) that developed on Windows when a peer or candidate became unreachable mid-session. A root-cause write-up and a deterministic repro were kept by Aster outside the fork.
- The fix was an isolated, code-only commit on `fix/windows-busy-loop`, based on the upstream release tag `noq-v1.0.0` so it would cherry-pick onto any later base: `2678dcd69`, cherry-picked `-x` onto the live upgrade branch as `d8daa2b18`. The iroh fork carried a companion recv-error log throttle on its own `fix/windows-busy-loop` (iroh row 5).
- Validation: on a Windows 11 host (rustc 1.96.0) the deterministic repro returned 10054 on every recv by default and `WouldBlock` once `SIO_UDP_CONNRESET` was disabled; `cargo check -p noq-udp` compiled natively. On macOS: `cargo check -p noq-udp --target x86_64-pc-windows-msvc`, clippy and fmt clean.
- Resolution (2026-07-02): absorbed upstream in `noq-v1.0.1` and dropped.

### 1.0 wave (2026-06-21)

| Upstream base | Tag | Pinned commit | Branch |
|---|---|---|---|
| `noq-v1.0.0` | `aster-noq-v1.0.0` | `ddb8829dbc1cd401f8643ba9b93c542ffee43577` | `upgrade/noq-v1.0.0` |

- Upstream shipped a coordinated 1.0 wave; every fork was re-ported. The patch stack was carried forward unchanged from rc.1 and cherry-picked clean.
- This cycle every tag pointed at exactly the commit Aster pinned (pin == tag == validated code; no docs-only `-pN` retags).
- Validation: per-fork fmt/clippy/tests, then `aster_transport_core` (229) and `aster` (68) Rust tests and `maturin develop` + 1117 Python tests.
- Local checkout at the end of the cycle: `aster-noq-v1.0.0`.

### rc.1 port (2026-06-07)

- Before the port Aster pinned `617899fe7e` (tag `aster-noq-v1.0.0-rc.0`), upstream base `noq-v1.0.0-rc.0` (`6ee7cf2f8`), branch `upgrade/noq-v1.0.0-rc.0`; stack range `noq-v1.0.0-rc.0..aster-noq-v1.0.0-rc.0`. Target `noq-v1.0.0-rc.1` (`c80da2500`).
- Ported and published: fork `main` mirrored upstream `main` (`33dba68d3`); branch `upgrade/noq-v1.0.0-rc.1` and tag `aster-noq-v1.0.0-rc.1` were pushed to `aster-rpc/noq`, based on `noq-v1.0.0-rc.1` (`c80da2500`).

| Commit | Purpose |
|---:|---|
| `7e0f3a7d8` | Cherry-pick of `b2982a787`: `read_into(&mut [u8])` / `poll_read_into`. |
| `6c1137d29` | Cherry-pick of `00cd03857`: poll-based `noq::poll_driver`. |
| `e968659c4` | `cargo fmt` after the rc1 port; the upstream rc1 checkout was not rustfmt-clean under the local toolchain once patched. |

- The iroh fork's patch block was pinned to `e968659c47057b18210a4a03dc2366c65fe8f654` instead of `branch = "main"`, because fork `main` then mirrored upstream.
- Validation: `cargo fmt --check`, `cargo test -p noq-proto --all-features`, `cargo test -p noq --all-features`.
- The rc.1 port command sequence was `git cherry-pick -x b2982a787 00cd03857` (optionally the docs commits `485a71caa 617899fe7`) onto `upgrade/noq-v1.0.0-rc.1`, then tag `aster-noq-v1.0.0-rc.1`. The Aster root patch block then pointed `noq`, `noq-udp` and `noq-proto` at `https://github.com/aster-rpc/noq`; it now points at the Forgejo repository.
