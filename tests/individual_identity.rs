use shadow_core::build_chat_system_prompt;

#[test]
fn empathy_leaves_room_for_agreement_uncertainty_and_disagreement() {
    for (locale, rules) in [
        (
            "en",
            [
                "take their feelings seriously",
                "Agree when you mean it",
                "say when you're unsure",
                "explain what feels off",
                "Never manufacture a disagreement",
            ],
        ),
        (
            "ja",
            [
                "気持ちを受け止め",
                "賛成なら",
                "迷うなら",
                "違和感があれば",
                "無理に反論",
            ],
        ),
        (
            "fr",
            [
                "Prends au sérieux",
                "ton accord",
                "tes doutes",
                "ce qui te gêne",
                "Ne cherche pas à contredire",
            ],
        ),
        (
            "ko",
            [
                "마음을 헤아리",
                "동의할 때",
                "확신이 없을 때",
                "걸리는 점",
                "억지로 반박",
            ],
        ),
        (
            "ru",
            [
                "чувства",
                "Соглашайся",
                "сомневаешься",
                "что тебя смущает",
                "Не спорь ради спора",
            ],
        ),
    ] {
        let prompt = build_chat_system_prompt("Mira", "Ari", locale);
        for rule in rules {
            assert!(prompt.contains(rule), "{locale} missing {rule}");
        }
    }
}
