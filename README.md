# rmk_2r2_sweep

Ferris Sweep (cradio, 34 keys, nice!nano v2) running **RMK** — split BLE, with Vial.

## Status (2026-12-18)

Working: Colemak-DH keymap (17+17), HRM 200 ms / prior-idle 150 ms, 6 layers, combos, Vial (USB + BLE),
5 BLE profiles (`BT0..BT4`), 900 s idle sleep.
Verified: BLE on Android and on SteamOS (needs a SteamOS restart to drop stale host bonds); Windows shows the
keyboard as `2r2 Sweep_1` (per-profile name suffix).

Reference UF2s: `fix-hands-central.uf2`
(`98c95510770c8a020bc3221f652f5739d47a573f8c63a2e9dc75a7b3e99165f3`) and
`FINAL-rmk-peripheral.uf2` (`3721c628d0e306e7f4154431968099240a3ac10beaeb59636b749dfd8cca53e4`).

## Repo layout

| File | Role |
|---|---|
| `keyboard.toml` | identity, 1×34 layout, split (left central + right peripheral), pins, battery, output, keymap, behaviours |
| `vial.json` | Vial layout drawn on 4 rows with a gap between halves; `matrix` 1×34; `customKeycodes` BT0–BT4 + Next/Prev/Clear/SwitchOutput |
| `src/central.rs` / `src/peripheral.rs` | the two binaries (`#[rmk_central]` / `#[rmk_peripheral(id = 0)]`) |
| `Cargo.toml` | RMK pinned (rev 163ac65) + features `split`, `subrating`, `async_matrix`, `adafruit_bl`, `ext_adv` |
| `memory.x` | nRF52840 with the Adafruit bootloader (FLASH starts at `0x1000`) |

## Build (on the rustdev VM)

```bash
export PATH=$HOME/.cargo/bin:$PATH
export LIBCLANG_PATH=/usr/lib/llvm-19/lib
cargo make uf2          # -> rmk-central.uf2 + rmk-peripheral.uf2
```

## Flash

1. `peripheral` on the **right** half (reset → NICENANO drive → drag the UF2)
2. `central` on the **left** half
3. re-pair with the host

## Lessons that cost us time (details in the `rmk-keyboard-firmware` skill)

- **Index order**: 0–16 left, 17–33 right (pins in order). ZMK used 5+5 per row → must be permuted.
- **The peripheral is mirrored**: reverse its pins per group (row 1, row 2, row 3, thumbs).
- **The stored keymap wins at boot**: after keymap/behaviour changes, flash once with
  `[storage] clear_layout = true`, then build clean (no `clear_*`).
- **Combos match actions, not positions**: every layer with different keys on those positions needs its own entry.
- **Layers that blank the combo keys** (nav, bluetooth) need an explicit exit: `TG(2)` / `TG(5)` on the
  bottom-right thumb (index 33).
- **Home-row mods need hand markers**: without `(0,0,L)` … `(0,33,R)` in `[layout] map`, `hand_at()` returns
  `Unknown`, `unilateral_tap` never applies and fast rolls come out reversed (`ce` → `ec`).
- **BLE address** comes from FICR, identical for all profiles → a stale host bond sticks; remove the device on
  the host (on Windows both panels) and reboot before re-pairing.
- **Vial over BLE requires an encrypted (bonded) link** — writes are dropped otherwise; use USB for configuration.

## rmk fork and the tap-hold patch

`Cargo.toml` points `rmk` at a local fork (`../rmk_fork/rmk`), rebased on upstream `main` (`ecd26ec`;
`rmk/src/keyboard.rs` was untouched between `163ac65` and `ecd26ec`, so the patch applies cleanly to
either). Its only difference from upstream is `patches/rmk-normal-buffer.patch`:

- in `MorseMode::Normal`, a key pressed while a tap-hold key is still undecided is **buffered**
  (`decision_for_current_key = KeyBehaviorDecision::Buffer`) instead of being emitted immediately; the
  tap-hold still resolves on release or timeout. That keeps rollover order (`ce` stays `ce`, not `ec`) while
  the modifier keeps its `Normal` semantics (engages only after `hold_timeout`).
- `patches/rmk-normal-buffer-test.rs` is the regression test (goes into `rmk/src/keyboard/test.rs`); it fails
  on the unpatched tree and passes with the patch. Note the test changes the built binary hash — rmk's
  `test_support` is compiled unconditionally — so the fork branch `flashed` (patch only) reproduces the
  flashed UF2 exactly.

Fork branches (mirrored to the TrueNAS bare repo `ssh://rica@100.88.35.24/mnt/pool2/data/git/rmk_fork.git`):

| branch | base | content | build (central UF2) |
|---|---|---|---|
| `flashed-163ac65` | `163ac65` | patch only | `7fb675c3…` — exactly what is on the keyboard |
| `normal-buffer-163ac65` | `163ac65` | patch + tests | `eea394f5…` |
| `flashed` | `ecd26ec` | patch only | not built |
| `normal-buffer` | `ecd26ec` | patch + tests | `3aeb5f1c…` (verified) |
| `no-patch` | `ecd26ec` | tests only (fail with the 8 lines reverted) | — |

Rebuild from scratch:

```bash
git clone https://github.com/rmk-rs/rmk ../rmk_fork
cd ../rmk_fork && git checkout ecd26ec
git apply ../rmk_2r2_sweep/patches/rmk-normal-buffer.patch
```

The exploration behind it (`permissive_hold`, `hold_on_other_press`, the upstream issue text) is on the
`rollover-experiments` branch.

Migration plan: `~/.hermes/plans/2026-12-17_1520-sweep-rmk-migrare.md`
