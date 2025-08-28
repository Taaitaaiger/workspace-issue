fn main() {
    #[cfg(feature = "fail_build")]
    assert!(false);
}