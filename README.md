# rmk_2r2_sweep

Ferris Sweep (cradio, 34 taste, nice!nano v2) pe **RMK** — split BLE, cu Vial.

## Stare (17.12.2026)

Merge: keymap Colemak-DH (17+17), HRM 200 ms / prior-idle 150 ms, 6 layere, combos, Vial (USB + BLE),
5 profiluri BLE (`BT0..BT4`), sleep 900 s.
Verificat: BLE pe Android și pe SteamOS (după restart la SteamOS). Deschis: laptopul Windows.

UF2 de referință: `bt6-clean-central.uf2` (`2f703662258f2f452766621808eb8b926a2819a7c08640cd1bd48d5e0a09843d`) +
`FINAL-rmk-peripheral.uf2` (`3721c628d0e306e7f4154431968099240a3ac10beaeb59636b749dfd8cca53e4`).

## Structură

| Fișier | Rol |
|---|---|
| `keyboard.toml` | identitate, layout 1×34, split (central stânga + peripheral dreapta), pini, baterie, output, keymap, behaviors |
| `vial.json` | layout Vial pe 4 rânduri cu gol între jumătăți; `matrix` 1×34; `customKeycodes` BT0–BT4 + Next/Prev/Clear/SwitchOutput |
| `src/central.rs` / `src/peripheral.rs` | cele două binare (`#[rmk_central]` / `#[rmk_peripheral(id = 0)]`) |
| `Cargo.toml` | RMK pinned (rev 163ac65) + features `split`, `subrating`, `async_matrix`, `adafruit_bl` |
| `memory.x` | nRF52840 cu bootloader Adafruit (FLASH de la `0x1000`) |

## Build (pe rustdev)

```bash
export PATH=$HOME/.cargo/bin:$PATH
export LIBCLANG_PATH=/usr/lib/llvm-19/lib
cargo make uf2          # -> rmk-central.uf2 + rmk-peripheral.uf2
```

## Flash

1. `central` pe jumătatea **stângă** (double-tap reset → drive NICENANO → drag UF2)
2. `peripheral` pe jumătatea **dreaptă** (întîi perifericul, apoi centralul)
3. re-pair cu hostul

## Rețete care au costat (detalii în skill-ul `rmk-keyboard-firmware`)

- **Ordinea indexurilor**: 0–16 stânga, 17–33 dreapta (pinii în ordine). ZMK avea 5+5 pe rînd → de permutat.
- **Perifericul e oglindit**: pinii lui se inversează pe grupuri (rînd 1, rînd 2, rînd 3, thumbs).
- **Keymap-ul din storage cîștigă la boot**: după modificări, o flash-are cu `[storage] clear_layout = true`,
  apoi build curat (fără `clear_*`).
- **Combos pe acțiuni, nu pe poziții**: fiecare layer cu alte taste pe acele poziții are nevoie de propria intrare.
- **Ieșirea din layerele cu `No`** (nav, bluetooth) e explicită: `TG(2)` / `TG(5)` pe thumb-ul dreapta-jos (index 33).
- **Adresa BLE** e din FICR (aceeași pe toate profilele) → un bond vechi pe host se agață; șterge dispozitivul
  din host (ambele panouri pe Windows) + reboot înainte de re-pair.

Planul de migrare: `~/.hermes/plans/2026-12-17_1520-sweep-rmk-migrare.md`
