use shadow_core::*;

#[test]
fn web_actions_keep_the_content_and_destination_together() {
    let mut guidance = String::new();
    append_feature_guidance(&mut guidance);
    for (content, actions, destination) in [
        (
            "Public conversation",
            [
                "Talk with my Shadow",
                "自分のShadowと話す",
                "Discuter avec mon Shadow",
            ],
            "Normal Chat",
        ),
        (
            "Own Shadow's answer",
            ["Chat", "話す", "Discuter avec ce Shadow"],
            "Reflection Talk",
        ),
    ] {
        let row = guidance
            .lines()
            .find(|line| line.starts_with(content))
            .unwrap();
        assert!(row.ends_with(destination));
        for action in actions {
            assert!(row.contains(action));
        }
    }
}

#[test]
fn feature_guidance_is_explicitly_scoped_to_normal_chat() {
    for locale in ["en", "ja", "fr"] {
        let mut prompt = build_chat_system_prompt("Mira", "Ari", locale);
        assert!(!prompt.contains("GURUCHA"));
        append_feature_guidance(&mut prompt);
        assert!(prompt.contains("Shadow Chat / シャドウチャット / Chat de Shadows"));
        assert!(prompt.contains("exactly two Shadows"));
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
