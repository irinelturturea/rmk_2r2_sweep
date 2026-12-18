# Issue text — rmk-rs/rmk

**Title:** `Normal` tap-hold: key pressed while the tap-hold is undecided is emitted before it (rollover order differs from ZMK `tap-preferred`)

## Summary

With a `Normal`-mode tap-hold key (e.g. `MT(B, LShift)`, home-row mod), pressing a second key while the
tap-hold is still undecided sends the **second key first** and the tap of the tap-hold afterwards. When the
two keys are typed as a rollover (`c` then `e`, both released in order), the host receives `e` then `c`.

ZMK's `tap-preferred` (the ZMK equivalent of `Normal`) buffers the key pressed during the decision window and
emits both in press order, which is what the same keymap did on ZMK.

## Reproduction (code, no hardware)

`rmk/src/keyboard/test.rs`, config with the tap-hold profile in `Normal` mode:

```rust
let mut config = BehaviorConfig::default();
config.morse.profiles.clear();
let _ = config.morse.profiles.push(MorseProfile::new(Some(true), Some(MorseMode::Normal), None, None));
let mut keyboard = create_test_keyboard_with_config(config);

// (2,1) = thp!(A, LShift, 0), (3,2) = k!(X)
keyboard.process_inner(KeyboardEvent::key(2, 1, true)).await;
keyboard.process_inner(KeyboardEvent::key(3, 2, true)).await;
assert!(!keyboard.held_keycodes().contains(&HidKeyCode::X));
```

Result on `163ac65`: fails — `X` is already held after the second press
(`rmk/src/keyboard.rs`, `make_decisions_for_keys`: for `MorseMode::Normal` the current key's decision stays
`Ignore`, and `Ignore` is documented as "process normally", i.e. emit immediately).

The existing scenario tests encode the same behaviour, e.g. `rmk/tests/scenarios/morse_normal.toml`:

```toml
name = "mt_2"
steps = [ press MT(B, LShift), press A, release MT, release A ]
expect = [["A"], ["A"], ...]   # A before the B tap
```

## Expected (ZMK parity)

A key pressed while a tap-hold key is undecided should wait behind it:

```
press MT(B, LShift)  -> []
press A              -> []            (A buffered)
release MT           -> ["A"] + tap B, in that order
release A            -> ...
```

## Proposed change

In the `MorseMode::Normal` arm of `make_decisions_for_keys`, when the held tap-hold key is still
`KeyState::Pressed(_)` (i.e. unresolved), buffer the current key instead of leaving the decision `Ignore`:

```rust
if matches!(held_key.state, KeyState::Pressed(_)) {
    decision_for_current_key = KeyBehaviorDecision::Buffer;
}
```

(8-line patch; `patches/rmk-normal-buffer.patch` in our project.)

With that patch the ordering test above passes, but five scenario tests that encode the current behaviour fail
(`morse_normal::mt_2`, `morse_normal::lt_2`, `morse_normal::mt_timeout_1`, `morse_normal::mt_timeout_2`,
`morse_normal::lt_timeout_1`), so this is a deliberate behaviour question, not a silent fix.

## Question for maintainers

Is the current `Normal` ordering intended (documented anywhere?), or would buffering the current key in
`Normal` mode — matching ZMK's `tap-preferred` queueing — be acceptable, with those scenarios updated?

## Environment

- `rmk` rev `163ac6546601b50881d53d4320c748f5edee3eb0` (v0.9.0)
- keyboard: split BLE Ferris Sweep (nice!nano v2), `keyboard.toml`, 34 keys, `[behavior.morse] enable_flow_tap = true,
  prior_idle_time = "150ms", hold_timeout = "200ms"`, HRM profile `{ unilateral_tap = true, hold_timeout = "200ms" }`,
  hands marked in `[layout] map` (`(0,0,L)` …)
