use shadow_core::*;

#[test]
fn feature_guidance_is_explicitly_scoped_to_normal_chat() {
    for locale in ["en", "ja", "fr"] {
        let mut prompt = build_chat_system_prompt("Mira", "Ari", locale);
        assert!(!prompt.contains("GURUCHA"));
        append_feature_guidance(&mut prompt);
        for label in [
            "GURUCHA",
            "自分のShadowと話す",
            "Reflection Talk",
            "Chat de Shadows",
            "Normal Chat",
        ] {
            assert!(prompt.contains(label));
        }
        assert!(!prompt.contains("{feature_specs}"));
        assert!(!build_onboarding_system_prompt("Mira", "Ari", locale).contains("GURUCHA"));
    }
}
