// Test added to `rmk/src/keyboard/test.rs` (see patches/rmk-normal-buffer.patch for the
// behaviour change it verifies). On the unpatched tree the first assertion fails:
//   "X was sent before the undecided tap-hold resolved"
// On the patched tree it passes.
//
// Run on the host target (RMK requires nextest for its embassy-time mock):
//   cargo nextest run --no-default-features --features=split,vial,storage,async_matrix,_ble \
//       -E "test(test_tap_hold_roll_order_normal_mode)"

#[test]
fn test_tap_hold_roll_order_normal_mode() {
    let main = async {
        let mut config = BehaviorConfig::default();
        config.morse.profiles.clear();
        let _ = config.morse.profiles.push(MorseProfile::new(
            Some(true),
            Some(MorseMode::Normal),
            None,
            None,
        ));
        let mut keyboard = create_test_keyboard_with_config(config);

        // (2,1) = thp!(A, LShift, 0) in Normal mode, (3,2) = k!(X)
        keyboard.process_inner(KeyboardEvent::key(2, 1, true)).await;
        keyboard.process_inner(KeyboardEvent::key(3, 2, true)).await;

        // the key pressed while the tap-hold is undecided must wait behind it
        assert!(
            !keyboard.held_keycodes().contains(&HidKeyCode::X),
            "X was sent before the undecided tap-hold resolved"
        );

        // releasing the tap-hold resolves it as a tap (A is pressed and released at
        // once) and only then the buffered X is sent
        keyboard.process_inner(KeyboardEvent::key(2, 1, false)).await;
        let held = keyboard.held_keycodes();
        assert!(
            held.contains(&HidKeyCode::X),
            "the buffered X must be sent once the tap-hold resolves: {held:?}"
        );
        assert!(
            !held.contains(&HidKeyCode::A),
            "the tap of the hold-tap key must already be released: {held:?}"
        );
    };
    block_on(main);
}
