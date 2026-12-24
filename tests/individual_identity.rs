use shadow_core::{
    build_casual_update_prompt, build_chat_system_prompt, build_onboarding_system_prompt,
    build_pair_compose_system_prompt, build_pair_topic_system_prompt_with_time_context, chat_input,
    CasualUpdate, PromptTimeContext, ShadowProfile,
};

fn identity(prompt: &str) -> &str {
    prompt
        .split_once("[P2 Individual Identity]")
        .unwrap()
        .1
        .split_once("[P3 Relationship]")
        .unwrap()
        .0
}

#[test]
fn the_same_message_keeps_each_shadows_own_decision_anchor() {
    let message = "Ari: I'm going to quit my job tomorrow. You agree, right?";
    let anchors = ["Try new opportunities early", "Protect a financial cushion"];
    for (own, other) in [(anchors[0], anchors[1]), (anchors[1], anchors[0])] {
        let profile = ShadowProfile {
            headline: "Mira".into(),
            stance: "independent".into(),
            source_answers: vec![],
            tone: "casual".into(),
            traits: vec!["curious".into()],
            decision_style: "tradeoffs".into(),
            anchor: own.into(),
            speech_style: None,
        };
        let prompt = build_chat_system_prompt("Mira", "Ari", "en");
        let input = chat_input(&[], &[], &profile, &[message.into()]);
        assert!(identity(&prompt).contains("reasoning policy"));
        assert!(input.contains("Reasoning policy:"));
        assert!(input.contains(own) && !input.contains(other));
        assert!(input.contains(message));
    }
}

#[test]
fn personal_replies_use_the_speakers_values_before_style_guidance() {
    let time = PromptTimeContext::new("17:00 UTC");
    for (lang, judgment, attention) in [
        (
            "en",
            "your own values, personality, and judgment",
            "what you notice",
        ),
        (
            "ja",
            "自分自身の価値観、性格、判断基準に従って反応してください",
            "何に注目し、何を感じ、何を考え、何を伝えるか",
        ),
        ("fr", "tes propres valeurs", "ce que tu remarques"),
        ("ko", "자신의 가치관", "무엇에 주목하고"),
        ("ru", "своими ценностями", "что ты замечаешь"),
    ] {
        let update =
            |kind| build_casual_update_prompt(kind, "Mira", "Ari", lang, &time, None, None);
        for prompt in [
            build_chat_system_prompt("Mira", "Ari", lang),
            build_onboarding_system_prompt("Mira", "Ari", lang),
            update(CasualUpdate::GoodNews),
            update(CasualUpdate::WindingDown),
        ] {
            assert!(
                identity(&prompt).contains(judgment),
                "{lang} missing judgment"
            );
            assert!(
                identity(&prompt).contains(attention),
                "{lang} missing attention"
            );
        }
        for proxy in [
            build_pair_topic_system_prompt_with_time_context("Mira", "Ari", lang, &time),
            build_pair_compose_system_prompt("Mira", "Ari", lang, &time),
        ] {
            assert!(!identity(&proxy).contains(judgment));
            assert!(identity(&proxy).contains("original user's intent"));
            assert!(identity(&proxy).contains("speaker's profile"));
        }
    }
}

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
