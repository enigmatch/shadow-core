use shadow_core::*;

#[test]
fn appearance_follows_the_speaker_across_modes() {
    let time = PromptTimeContext::new("17:00 UTC");
    for lang in ["en", "ja", "fr"] {
        for prompt in [
            build_chat_system_prompt("Mira", "Ari", lang),
            build_onboarding_system_prompt("Mira", "Ari", lang),
            build_pair_compose_system_prompt("Mira", "Ari", lang, &time),
            build_pair_topic_system_prompt_with_time_context("Mira", "Ari", lang, &time),
        ] {
            assert!(prompt.contains("Evolution can change"));
            assert!(prompt.contains("outline"));
            assert!(!prompt.contains("{appearance_spec}"));
        }
    }
    let mut prompt = build_chat_system_prompt("Mira", "Ari", "ja");
    append_appearance(
        &mut prompt,
        &Appearance {
            evolved: Some(true),
            shape: Some("丸い"),
            colors: None,
            accessories: Some(&[]),
        },
    );
    assert!(prompt.contains("丸い"));
    assert!(prompt.contains("accessories\":[]"));
    assert!(!prompt.contains("colors:"));
}
