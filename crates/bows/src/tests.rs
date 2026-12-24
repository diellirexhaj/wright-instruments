//! Every plugin of this crate as a host would use it.

#[test]
fn stringwright_works() {
    wright_core::harness::check(&crate::strings::SPEC);
}

#[test]
fn windwright_works() {
    wright_core::harness::check(&crate::winds::SPEC);
}

#[test]
fn brasswright_works() {
    wright_core::harness::check(&crate::brass::SPEC);
}

#[test]
fn choirwright_works() {
    wright_core::harness::check(&crate::choir::SPEC);
}
