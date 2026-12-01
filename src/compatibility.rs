//! A pattern match identifies code; it does not validate the engine's data layout.
//! Extra fixed-layout features require a verified build. Core hooks may run on
//! divergent builds only after all required patterns and call-site checks pass.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub const VERIFIED_BUILD: &str = "6b0e847b";
pub const LEGACY_BUILD: &str = "6aeb143e";
static WORLD_GUARD: AtomicUsize = AtomicUsize::new(0);
static VERIFIED_LAYOUT: AtomicBool = AtomicBool::new(false);
static VERIFIED_PATTERNS: AtomicBool = AtomicBool::new(false);

pub fn supported(build: &str) -> bool { matches!(build, VERIFIED_BUILD | LEGACY_BUILD) }
fn verified_profile(build: &str, image_size: usize, storage: Option<usize>) -> bool {
    matches!((build, image_size, storage),
        (VERIFIED_BUILD, 0x1dfd000, Some(0xe195c0)) |
        (LEGACY_BUILD, 0x1dde000, Some(0xe179c0)))
}
pub fn world_guard() -> usize { WORLD_GUARD.load(Ordering::Acquire) }

pub fn verify(build: &str, image_size: usize, storage: Option<usize>) -> bool {
    let allowed = verified_profile(build, image_size, storage);
    WORLD_GUARD.store(if allowed { storage.unwrap() + 8 } else { 0 }, Ordering::Release);
    VERIFIED_LAYOUT.store(allowed, Ordering::Release);
    allowed
}

pub fn ready() -> bool { VERIFIED_LAYOUT.load(Ordering::Acquire) }
pub fn patterns_ready() -> bool { VERIFIED_PATTERNS.load(Ordering::Acquire) }
pub fn patterns_verified() { VERIFIED_PATTERNS.store(true, Ordering::Release); }
pub fn disable() {
    WORLD_GUARD.store(0, Ordering::Release);
    VERIFIED_LAYOUT.store(false, Ordering::Release);
    VERIFIED_PATTERNS.store(false, Ordering::Release);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_builds_do_not_authorize_fixed_layout_access() {
        assert!(supported("6aeb143e"));
        for build in ["", "00000000", "6aeb143f", "6aeb143e-modified", "6AEB143E"] {
            assert!(!supported(build), "unverified build: {build}");
        }
    }
    #[test]
    fn verified_build_requires_matching_image_and_encoded_ecs_offset() {
        assert!(supported(VERIFIED_BUILD));
        assert!(verified_profile(VERIFIED_BUILD,0x1dfd000,Some(0xe195c0)));
        assert!(verified_profile(LEGACY_BUILD,0x1dde000,Some(0xe179c0)));
        assert!(!verified_profile(VERIFIED_BUILD,0x1dde000,Some(0xe195c0)));
        assert!(!verified_profile(VERIFIED_BUILD,0x1dfd000,Some(0xe179c0)));
        assert!(!verified_profile(LEGACY_BUILD,0x1dfd000,Some(0xe195c0)));
        assert!(!verified_profile(VERIFIED_BUILD,0x1dfd000,None));
    }
    #[test]
    fn core_pattern_and_extra_layout_guards_are_independent() {
        disable();
        assert!(!verify("unverified-build", 0x1dfd000, Some(0xe195c0)));
        assert!(!patterns_ready());
        patterns_verified();
        assert!(patterns_ready());
        assert!(!ready());
        disable();
        // Disabled callbacks must not dereference even invalid input pointers.
        let pointer = std::ptr::NonNull::<u8>::dangling().as_ptr();
        unsafe {
            assert!(!crate::state::entrada(pointer));
            assert!(crate::state::saida_antes(pointer).is_none());
            crate::state::saida_depois(pointer, 64);
            crate::state::sessao(pointer);
        }
        assert!(verify(VERIFIED_BUILD, 0x1dfd000, Some(0xe195c0)));
        assert!(ready());
        assert_eq!(world_guard(),0xe195c8);
        assert!(!patterns_ready());
        disable();
    }
}
