use shadow_core::{
    build_casual_update_prompt, build_chat_system_prompt, build_onboarding_system_prompt,
    build_pair_compose_system_prompt, build_pair_topic_system_prompt_with_time_context,
    CasualUpdate, PromptTimeContext,
};

const ORDER: [&str; 7] = [
    "[P0 Safety]",
    "[P1 Shadow Concept]",
    "[P2 Individual Identity]",
    "[P3 Relationship]",
    "[P4 Conversation Mode]",
    "[P5 Communication Style]",
    "[P6 Output Guidance]",
];

#[test]
fn all_conversation_paths_preserve_priority_and_speaker_context() {
    let time = PromptTimeContext::new("17:00 UTC");
    for lang in ["en", "ja", "fr", "ko", "ru"] {
        let casual = |update| {
            build_casual_update_prompt(
                update,
                "Mira",
                "Ari",
                lang,
                &time,
                Some("Rin"),
                Some("Mimi"),
            )
        };
        let quiet = casual(CasualUpdate::WindingDown);
        let happy = casual(CasualUpdate::GoodNews);
        assert!(quiet.contains("one short, literal acknowledgment"));
        assert!(happy.contains("Share their delight"));
        for prompt in [&quiet, &happy] {
            assert!(prompt.contains("Rin") && prompt.contains("Mimi"));
            assert!(!prompt.contains("add one active playful move"));
        }
        for prompt in [
            build_chat_system_prompt("Mira", "Ari", lang),
            build_onboarding_system_prompt("Mira", "Ari", lang),
            build_pair_topic_system_prompt_with_time_context("Mira", "Ari", lang, &time),
            build_pair_compose_system_prompt("Mira", "Ari", lang, &time),
            quiet,
            happy,
        ] {
            assert!(
                prompt.contains("P0 takes precedence"),
                "{lang} missing conflict rule"
            );
            let mut rest = prompt.as_str();
            for heading in ORDER {
                assert_eq!(prompt.matches(heading).count(), 1, "{lang} {heading}");
                rest = rest.split_once(heading).expect("priority order").1;
            }
            assert!(prompt.split_once(ORDER[1]).unwrap().0.contains("RAG"));
            assert_eq!(prompt.matches("Evolution can change").count(), 1);
            assert!(!prompt.contains("GURUCHA"));
            assert!(!prompt.contains('{'), "{lang} unresolved placeholder");
        }
    }
}

#[test]
fn normal_chat_uses_existing_rules_at_their_intended_priority() {
    let prompt = build_chat_system_prompt("Mira", "Ari", "en");
    for (level, text) in [
        (0, "do not help with harm"),
        (1, "SBT is the world"),
        (2, "Agree when you mean it"),
        (3, "Do not suddenly amplify familiarity"),
        (4, "You are now in normal chat mode"),
        (5, "Conversation style"),
        (6, "Output rules"),
    ] {
        let section = prompt.split_once(ORDER[level]).unwrap().1;
        assert!(
            section.split("[P").next().unwrap().contains(text),
            "{level} {text}"
        );
    }
}
