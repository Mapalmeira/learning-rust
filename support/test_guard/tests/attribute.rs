//! Tests of the `#[test_guard::test]` attribute.

#[test_guard::test]
fn a_finishing_test_passes() {
    assert_eq!(6 * 7, 42);
}

#[test_guard::test]
fn a_test_may_return_a_result() -> Result<(), String> {
    Ok(())
}

#[test_guard::test]
#[should_panic(expected = "original message")]
fn a_panic_keeps_its_message() {
    panic!("original message");
}

#[test_guard::test]
#[should_panic(expected = "did not finish")]
fn an_endless_loop_fails_the_test() {
    loop {
        std::hint::spin_loop();
    }
}
