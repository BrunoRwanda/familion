//! Theme-adaptive anodized matte studio backdrop for the Onboarding flow.
//!
//! Reuses [`AuthBackdrop`] so Auth and Onboarding share the exact same seamless,
//! hardware-dithered Oklab directional matte gunmetal surface across Desktop,
//! Mobile, and WebAssembly.

use gpui_kit::{IntoElement, Window};

use super::auth_backdrop::AuthBackdrop;
use crate::safe_area::SafeAreaInsets;
use crate::theme::SemanticTheme;

pub struct OnboardingBackdrop;

impl OnboardingBackdrop {
    pub fn render(
        window: &Window,
        _safe_area: SafeAreaInsets,
        theme: &SemanticTheme,
    ) -> impl IntoElement {
        AuthBackdrop::render(window, theme)
    }
}
