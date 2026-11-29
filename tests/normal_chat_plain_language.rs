use shadow_core::build_chat_system_prompt;

#[test]
fn normal_chat_defaults_to_concrete_advice_and_respects_style_preferences() {
    for (locale, advice, preference) in [
        (
            "en",
            "words they could actually say",
            "enjoy figurative language",
        ),
        ("ja", "そのまま相手に言える言葉", "比喩が好きだと伝えて"),
        (
            "fr",
            "des mots que la personne pourrait employer",
            "aimer le langage imagé",
        ),
    ] {
        let prompt = build_chat_system_prompt("Shadow", "User", locale);
        assert!(
            prompt.contains(advice),
            "missing concrete advice guidance for {locale}"
        );
        assert!(
            prompt.contains(preference),
            "missing style preference guidance for {locale}"
        );
    }
}
