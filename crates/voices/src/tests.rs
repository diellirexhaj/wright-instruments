//! What every plugin of this crate has to pass.

use wright_core::harness::check;

#[test]
fn chantwright_passes_the_common_checks() {
    check(&crate::chant::SPEC);
}
