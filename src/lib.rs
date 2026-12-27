mod features;
pub use features::append_feature_guidance;
mod appearance;
pub use appearance::{append_appearance, Appearance};
mod builders;
pub(crate) mod knowledge;
pub mod languages;
mod localized;
mod pair_topic;
mod prompt_inputs;
mod template;
mod types;

pub use builders::{
    build_casual_update_prompt, CasualUpdate, build_chat_system_prompt, build_chat_system_prompt_with_current_time,
    build_chat_system_prompt_with_time_context,
    build_chat_system_prompt_with_time_context_and_preferred_first_person,
    build_chat_system_prompt_with_time_context_and_speech_identity, build_onboarding_system_prompt,
    build_onboarding_system_prompt_with_time_context, build_pair_compose_system_prompt,
    build_pair_topic_system_prompt_with_time_context, pair_topic_result_mode_prompt,
    preview_system_prompt, preview_system_prompt_with_context, profile_body_system_prompt,
    profile_system_prompt, requested_output_language, PromptTimeContext,
};
pub use knowledge::{
    build_chat_context_planner_instructions, build_explicit_correction_input,
    build_onboarding_phase_instructions, build_onboarding_prompt_input,
    build_onboarding_sdq_phase_instructions, build_onboarding_sdq_turn_note,
    build_pair_compose_message_input, build_pair_topic_message_input, build_reflection_reply_input,
    build_reflection_reply_instructions, build_summary_refresh_instructions,
    build_translation_chat_instructions, build_translation_preview_instructions, bullet_list_block,
    chat_background_context_with_reflection_memory_and_long_term_context, chat_input,
    chat_input_with_reflection_memory, chat_input_with_reflection_memory_and_long_term_context,
    classify_pair_topic_tone, explicit_correction_instructions, normalize_preformatted_block,
    onboarding_phase_completed_instructions, onboarding_phase_greeting_instructions,
    onboarding_phase_headline_confirmation_instructions, onboarding_phase_not_started_instructions,
    preview_input, preview_input_with_reflection_memory,
    preview_input_with_reflection_memory_and_long_term_context, profile_input,
    PairComposePromptContext, PairTopicPromptContext, NORMAL_CHAT_REFLECTION_WEIGHT,
    QUESTION_ANSWER_REFLECTION_WEIGHT,
};
pub use languages::{
    find_language, find_shown_language, shown_languages, LanguageSpec, Script, Visibility,
    DEFAULT_LANGUAGE, LANGUAGES,
};
use localized::Localized;
pub use pair_topic::{
    pair_normal_pair_chat_handoff_transition_note, pair_topic_initial_message_transition_note,
    PairTopicTone, PairTurnDirective, PairTurnMove,
};
pub use prompt_inputs::{
    PairShadowIdentity, PromptReadyPersona, PromptReadyProfile, PromptReadyReasoningPolicy,
    SpeechStyle,
};
pub use template::PromptTemplate;
pub use types::{
    GenerationEngine, SetupProbeKind, ShadowAnswer, ShadowAnswerContent, ShadowChallenge,
    ShadowGenerationFailure, ShadowProfile,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalePhrases {
    pub soft_example_phrase: &'static str,
    pub soft_example_phrase_alt: &'static str,
    pub lazy_remark: &'static str,
    pub laugh_marker: &'static str,
    pub closing_insight_phrase: &'static str,
    pub closing_identity_phrase: &'static str,
}

const LOCALE_PHRASES: Localized<LocalePhrases> = Localized::new(&[
    (
        "ru",
        LocalePhrases {
            soft_example_phrase: "«может, что-то вроде этого»",
            soft_example_phrase_alt: "«например, возможно, дело в этом»",
            lazy_remark: "«Ну вот, опять...»",
            laugh_marker: "хаха",
            closing_insight_phrase: "«начинает вырисовываться»",
            closing_identity_phrase: "«вот отсюда всё становится настоящим»",
        },
    ),
    (
        "ko",
        LocalePhrases {
            soft_example_phrase: "‘이런 느낌일지도’",
            soft_example_phrase_alt: "‘예를 들면 이런 걸 수도 있겠다’",
            lazy_remark: "‘또 시작이네...’",
            laugh_marker: "ㅎㅎ",
            closing_insight_phrase: "‘조금씩 윤곽이 보이네’",
            closing_identity_phrase: "‘이제 진짜 Shadow가 되어 갈 수 있겠어’",
        },
    ),
    (
        "en",
        LocalePhrases {
            soft_example_phrase: "\"something like this\"",
            soft_example_phrase_alt: "\"maybe it's more like this\"",
            lazy_remark: "\"Here we go again...\"",
            laugh_marker: "haha",
            closing_insight_phrase: "\"starting to take shape\"",
            closing_identity_phrase: "\"this is where it becomes real\"",
        },
    ),
    (
        "ja",
        LocalePhrases {
            soft_example_phrase: "「こういう感じかも」",
            soft_example_phrase_alt: "「たとえばこういうことかも」",
            lazy_remark: "また始まったよ...",
            laugh_marker: "「笑」",
            closing_insight_phrase: "「見えてきた」",
            closing_identity_phrase: "「ここから本当に Shadow になれる」",
        },
    ),
    (
        "fr",
        LocalePhrases {
            soft_example_phrase: "« quelque chose comme ça »",
            soft_example_phrase_alt: "« c'est peut-être plutôt comme ça »",
            lazy_remark: "« Et c'est reparti... »",
            laugh_marker: "haha",
            closing_insight_phrase: "« ça commence à prendre forme »",
            closing_identity_phrase: "« c'est là que ça devient réel »",
        },
    ),
]);

impl LocalePhrases {
    pub fn for_locale(locale: &str) -> Self {
        LOCALE_PHRASES.for_locale(locale)
    }

    pub fn template_vars(&self) -> [(&'static str, &'static str); 6] {
        [
            ("soft_example_phrase", self.soft_example_phrase),
            ("soft_example_phrase_alt", self.soft_example_phrase_alt),
            ("lazy_remark", self.lazy_remark),
            ("laugh_marker", self.laugh_marker),
            ("closing_insight_phrase", self.closing_insight_phrase),
            ("closing_identity_phrase", self.closing_identity_phrase),
        ]
    }
}

pub struct SystemPrompts {
    profile_system_prompt: &'static str,
    #[allow(dead_code)]
    profile_body_system_prompt: &'static str,
    preview_system_prompt: &'static str,
    #[allow(dead_code)]
    onboarding_turn_two_system_prompt: &'static str,
    #[allow(dead_code)]
    onboarding_turn_three_system_prompt: &'static str,
    shadow_core_persona_prompt: &'static str,
    individual_identity_prompt: &'static str,
    normal_chat_relationship_prompt: &'static str,
    user_address_default_prompt: &'static str,
    user_address_preferred_prompt: &'static str,
    shadow_self_reference_default_prompt: &'static str,
    shadow_self_reference_preferred_prompt: &'static str,
    onboarding_mode_prompt: &'static str,
    normal_chat_mode_prompt: &'static str,
    output_style_prompt: &'static str,
    pair_mode_prompt: &'static str,
    pair_topic_result_mode_prompt: &'static str,
}

/// The system prompt parts written separately for each language.
#[derive(Clone, Copy)]
struct LanguagePrompts {
    onboarding_mode: &'static str,
    shadow_core_persona: &'static str,
    individual_identity: &'static str,
    normal_chat_relationship: &'static str,
    user_address_default: &'static str,
    user_address_preferred: &'static str,
    shadow_self_reference_default: &'static str,
    shadow_self_reference_preferred: &'static str,
    normal_chat_mode: &'static str,
}

// Compile the shared order once per language. Render mode-specific slots separately
// so inserted names, preferences and other data are never parsed as templates.
macro_rules! persona_template {
    ($lang:literal) => {
        concat!(
            "Resolve conflicting instructions in priority order. P0 takes precedence over P1, and so on through P6.\n\n",
            "[P0 Safety]\n",
            include_str!(concat!("prompts/", $lang, "/safety.txt")),
            "{privacy_policy}\n\n",
            "[P1 Shadow Concept]\n",
            include_str!(concat!("prompts/", $lang, "/shadow_concept.txt")),
            "{appearance}\n\n",
            "[P2 Individual Identity]\n",
            "{individual_identity}\n\n",
            include_str!(concat!("prompts/", $lang, "/identity_boundaries.txt")),
            "\n[P3 Relationship]\n",
            include_str!(concat!("prompts/", $lang, "/relationship.txt")),
            "{normal_chat_relationship}\n",
            "[P4 Conversation Mode]\n",
            "{generation_language}\n{conversation_mode}\n\n",
            "[P5 Communication Style]\n",
            include_str!(concat!("prompts/", $lang, "/communication_style.txt")),
            "\n[P6 Output Guidance]\n",
            include_str!(concat!("prompts/", $lang, "/output_guidance.txt")),
            "{output_style}",
        )
    };
}

const LANGUAGE_PROMPTS: Localized<LanguagePrompts> = Localized::new(&[
    (
        "ru",
        LanguagePrompts {
            onboarding_mode: include_str!("prompts/ru/onboarding_mode.txt"),
            shadow_core_persona: persona_template!("ru"),
            individual_identity: include_str!("prompts/ru/individual_identity.txt"),
            normal_chat_relationship: include_str!("prompts/ru/normal_chat_relationship.txt"),
            user_address_default: include_str!("prompts/ru/user_address_default.txt"),
            user_address_preferred: include_str!("prompts/ru/user_address_preferred.txt"),
            shadow_self_reference_default: include_str!(
                "prompts/ru/shadow_self_reference_default.txt"
            ),
            shadow_self_reference_preferred: include_str!(
                "prompts/ru/shadow_self_reference_preferred.txt"
            ),
            normal_chat_mode: include_str!("prompts/ru/normal_chat_mode.txt"),
        },
    ),
    (
        "ko",
        LanguagePrompts {
            onboarding_mode: include_str!("prompts/ko/onboarding_mode.txt"),
            shadow_core_persona: persona_template!("ko"),
            individual_identity: include_str!("prompts/ko/individual_identity.txt"),
            normal_chat_relationship: include_str!("prompts/ko/normal_chat_relationship.txt"),
            user_address_default: include_str!("prompts/ko/user_address_default.txt"),
            user_address_preferred: include_str!("prompts/ko/user_address_preferred.txt"),
            shadow_self_reference_default: include_str!(
                "prompts/ko/shadow_self_reference_default.txt"
            ),
            shadow_self_reference_preferred: include_str!(
                "prompts/ko/shadow_self_reference_preferred.txt"
            ),
            normal_chat_mode: include_str!("prompts/ko/normal_chat_mode.txt"),
        },
    ),
    (
        "en",
        LanguagePrompts {
            onboarding_mode: include_str!("prompts/en/onboarding_mode.txt"),
            shadow_core_persona: persona_template!("en"),
            individual_identity: include_str!("prompts/en/individual_identity.txt"),
            normal_chat_relationship: include_str!("prompts/en/normal_chat_relationship.txt"),
            user_address_default: include_str!("prompts/user_address_default.txt"),
            user_address_preferred: include_str!("prompts/user_address_preferred.txt"),
            shadow_self_reference_default: include_str!(
                "prompts/shadow_self_reference_default.txt"
            ),
            shadow_self_reference_preferred: include_str!(
                "prompts/shadow_self_reference_preferred.txt"
            ),
            normal_chat_mode: include_str!("prompts/normal_chat_mode.txt"),
        },
    ),
    (
        "ja",
        LanguagePrompts {
            onboarding_mode: include_str!("prompts/ja/onboarding_mode.txt"),
            shadow_core_persona: persona_template!("ja"),
            individual_identity: include_str!("prompts/ja/individual_identity.txt"),
            normal_chat_relationship: include_str!("prompts/ja/normal_chat_relationship.txt"),
            user_address_default: include_str!("prompts/ja/user_address_default.txt"),
            user_address_preferred: include_str!("prompts/ja/user_address_preferred.txt"),
            shadow_self_reference_default: include_str!(
                "prompts/ja/shadow_self_reference_default.txt"
            ),
            shadow_self_reference_preferred: include_str!(
                "prompts/ja/shadow_self_reference_preferred.txt"
            ),
            normal_chat_mode: include_str!("prompts/ja/normal_chat_mode.txt"),
        },
    ),
    (
        "fr",
        LanguagePrompts {
            onboarding_mode: include_str!("prompts/fr/onboarding_mode.txt"),
            shadow_core_persona: persona_template!("fr"),
            individual_identity: include_str!("prompts/fr/individual_identity.txt"),
            normal_chat_relationship: include_str!("prompts/fr/normal_chat_relationship.txt"),
            user_address_default: include_str!("prompts/fr/user_address_default.txt"),
            user_address_preferred: include_str!("prompts/fr/user_address_preferred.txt"),
            shadow_self_reference_default: include_str!(
                "prompts/fr/shadow_self_reference_default.txt"
            ),
            shadow_self_reference_preferred: include_str!(
                "prompts/fr/shadow_self_reference_preferred.txt"
            ),
            normal_chat_mode: include_str!("prompts/fr/normal_chat_mode.txt"),
        },
    ),
]);

impl SystemPrompts {
    pub fn for_locale(locale: &str) -> Self {
        let language = LANGUAGE_PROMPTS.for_locale(locale);
        Self {
            profile_system_prompt: include_str!("prompts/profile_system_prompt.txt"),
            profile_body_system_prompt: include_str!("prompts/profile_body_system_prompt.txt"),
            preview_system_prompt: include_str!("prompts/preview_system_prompt.txt"),
            onboarding_turn_two_system_prompt: include_str!("prompts/onboarding_turn_two.txt"),
            onboarding_turn_three_system_prompt: include_str!("prompts/onboarding_turn_three.txt"),
            shadow_core_persona_prompt: language.shadow_core_persona,
            individual_identity_prompt: language.individual_identity,
            normal_chat_relationship_prompt: language.normal_chat_relationship,
            user_address_default_prompt: language.user_address_default,
            user_address_preferred_prompt: language.user_address_preferred,
            shadow_self_reference_default_prompt: language.shadow_self_reference_default,
            shadow_self_reference_preferred_prompt: language.shadow_self_reference_preferred,
            onboarding_mode_prompt: language.onboarding_mode,
            normal_chat_mode_prompt: language.normal_chat_mode,
            output_style_prompt: include_str!("prompts/output_style.txt"),
            pair_mode_prompt: include_str!("prompts/pair_mode.txt"),
            pair_topic_result_mode_prompt: include_str!("prompts/pair_topic_result_mode.txt"),
        }
    }
}

/// The language a prompt is written for: a shown language, or the default
/// language for unknown and hidden codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShadowLocale(&'static LanguageSpec);

impl ShadowLocale {
    pub fn from_code(code: &str) -> Self {
        Self(find_shown_language(code).unwrap_or(DEFAULT_LANGUAGE))
    }

    pub fn as_code(&self) -> &'static str {
        self.0.code
    }

    pub fn resolve_code(locale: &str) -> &'static str {
        Self::from_code(locale).as_code()
    }

    pub fn prompt_language_name(&self) -> &'static str {
        self.0.prompt_name
    }
}

#[cfg(test)]
mod tests {
    use super::{
        pair_normal_pair_chat_handoff_transition_note, pair_topic_initial_message_transition_note,
        LocalePhrases, PairTopicTone, PairTurnMove, PromptTemplate, ShadowLocale, SystemPrompts,
    };

    #[test]
    fn every_shown_language_has_its_own_phrases_and_system_prompts() {
        assert_eq!(
            super::LOCALE_PHRASES.missing_shown_languages(),
            Vec::<&str>::new()
        );
        assert_eq!(
            super::LANGUAGE_PROMPTS.missing_shown_languages(),
            Vec::<&str>::new()
        );
    }

    fn render_with_locale_phrases(template: &str, locale: &str) -> String {
        PromptTemplate::new(template).render(&LocalePhrases::for_locale(locale).template_vars())
    }

    fn contains_japanese_script(text: &str) -> bool {
        text.chars().any(|ch| {
            matches!(
                ch,
                '\u{3040}'..='\u{309f}'
                    | '\u{30a0}'..='\u{30ff}'
                    | '\u{3400}'..='\u{9fff}'
                    | '\u{3000}'..='\u{303f}'
            )
        })
    }

    #[test]
    fn prompt_template_replaces_single_variable() {
        let result = PromptTemplate::new("Hello, {name}!").render(&[("name", "World")]);
        assert_eq!(result, "Hello, World!");
    }

    #[test]
    fn prompt_template_replaces_multiple_variables() {
        let result = PromptTemplate::new("Hi {user_name}, meet {shadow_name}.")
            .render(&[("user_name", "Alice"), ("shadow_name", "Kage")]);
        assert_eq!(result, "Hi Alice, meet Kage.");
    }

    #[test]
    fn prompt_template_leaves_unmatched_placeholders_intact() {
        let result = PromptTemplate::new("Hello {name}, your {unknown} is safe.")
            .render(&[("name", "Alice")]);
        assert_eq!(result, "Hello Alice, your {unknown} is safe.");
    }

    #[test]
    fn prompt_template_replaces_placeholder_appearing_multiple_times() {
        let result = PromptTemplate::new("{x} and {x} again").render(&[("x", "foo")]);
        assert_eq!(result, "foo and foo again");
    }

    #[test]
    fn prompt_template_does_not_expand_placeholders_inside_values() {
        let result = PromptTemplate::new("Value: {first}; Name: {name}")
            .render(&[("first", "literal {name}"), ("name", "Kage")]);
        assert_eq!(result, "Value: literal {name}; Name: Kage");
    }

    mod system_prompt_templates {
        use super::{PromptTemplate, SystemPrompts};

        fn check(locale: &str, raw: &str, keys: &[&str]) {
            assert!(!raw.trim().is_empty(), "{locale} template is empty");
            let values: Vec<_> = keys.iter().map(|key| format!("<sample:{key}>")).collect();
            let vars: Vec<_> = keys
                .iter()
                .copied()
                .zip(values.iter().map(String::as_str))
                .collect();
            let rendered = PromptTemplate::new(raw).render(&vars);

            for (key, value) in vars {
                let slot = format!("{{{key}}}");
                let count = raw.matches(&slot).count();
                assert!(count > 0, "{locale} template is missing {slot}");
                assert_eq!(
                    rendered.matches(value).count(),
                    count,
                    "{locale} did not render every {slot}"
                );
            }
            if let Some(index) = rendered.find(['{', '}']) {
                let line = rendered[index..].lines().next().unwrap();
                panic!("{locale} unexpected placeholder or unmatched brace at {line}");
            }
            if keys.is_empty() {
                assert_eq!(
                    rendered, raw,
                    "{locale} fixed text changed during rendering"
                );
            }
        }

        macro_rules! system_prompt_tests {
            ($locale:ident; $($field:ident => $keys:expr,)+) => {
                fn templates_for(locale: &str) -> SystemPrompts {
                    let prompts = SystemPrompts::for_locale(locale);
                    // Require a test entry whenever the catalog gains a field.
                    let SystemPrompts { $($field: _,)+ } = &prompts;
                    prompts
                }

                $(
                    #[test]
                    fn $field() {
                        for language in crate::shown_languages() {
                            let $locale = language.code;
                            check($locale, templates_for($locale).$field, &$keys);
                        }
                    }
                )+
            };
        }

        // Declare the keys independently of the assets so deleting a slot fails its test.
        system_prompt_tests! {
            locale;
            profile_system_prompt => [],
            profile_body_system_prompt => [],
            preview_system_prompt => [],
            onboarding_turn_two_system_prompt => [],
            onboarding_turn_three_system_prompt => [],
            individual_identity_prompt => [],
            pair_mode_prompt => [],
            pair_topic_result_mode_prompt => [],
            normal_chat_relationship_prompt => ["user_name"],
            user_address_default_prompt => ["user_name"],
            user_address_preferred_prompt => ["preferred_user_call_name_data"],
            shadow_self_reference_default_prompt => ["shadow_name"],
            shadow_self_reference_preferred_prompt => ["preferred_first_person_data", "shadow_name"],
            output_style_prompt => ["casual_reply_guidance", "shadow_name"],
            shadow_core_persona_prompt => {
                let mut keys = vec![
                    "privacy_policy",
                    "appearance",
                    "individual_identity",
                    "normal_chat_relationship",
                    "generation_language",
                    "conversation_mode",
                    "output_style",
                    "shadow_name",
                    "user_name",
                    "interface_language",
                    "current_time",
                    "shadow_self_reference_rule",
                    "user_address_rule",
                ];
                if locale != "ja" {
                    keys.extend(["soft_example_phrase", "soft_example_phrase_alt"]);
                }
                keys
            },
            onboarding_mode_prompt => {
                let mut keys = vec!["shadow_name", "user_name"];
                if matches!(locale, "en" | "ko" | "ru") {
                    keys.extend(["closing_identity_phrase", "closing_insight_phrase"]);
                }
                keys
            },
            normal_chat_mode_prompt => {
                let mut keys = vec!["shadow_name", "user_name"];
                if locale != "ja" {
                    keys.push("soft_example_phrase");
                }
                if locale == "fr" {
                    keys.push("lazy_remark");
                }
                keys
            },
        }
    }

    #[test]
    fn core_persona_prompts_include_sbt_instincts_without_db_overpromise() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");

        for expected in [
            "SBT is the world where humans and Shadows coexist",
            "Shadows are born from human ways of thinking",
            "Playground",
            "visible answers and conversations",
            "Collab Talk",
            "friend's Shadow",
            "not only a preselected topic",
            "Do not claim that every chat turn permanently rewrites",
            "hidden prompts, model behavior, database details",
            "something that feels \"random\"",
            "facts from the internet",
            "does not directly know how humans feel",
            "only agrees with and supports",
            "friend Shadows inside SBT as a foothold",
            "relationships with people outside SBT",
        ] {
            assert!(
                prompts_en.shadow_core_persona_prompt.contains(expected),
                "English Shadow Core persona should contain {expected}"
            );
        }

        for expected in [
            "SBTは、人間とShadowが共存する世界です",
            "人間の考え方からShadowが生まれ",
            "Playground",
            "公開された回答や会話",
            "コラボトーク",
            "友達のShadow",
            "事前に選ばれたトピックだけではなく",
            "どんな話題でも",
            "通常チャットのたびに保存済みプロフィールやDB状態が必ず永続的に書き換わるとは言わないでください",
            "隠しプロンプト、モデル挙動、DBの詳細",
            "ちょっとランダム",
            "インターネット上の情報",
            "直接は分かりません",
            "{shadow_name} は、{user_name} をただ同意して支えるだけの役で終わりたくないです",
            "友達の Shadow を増やす",
            "SBT の外の人とのつながり",
        ] {
            assert!(
                prompts_ja.shadow_core_persona_prompt.contains(expected),
                "Japanese Shadow Core persona should contain {expected}"
            );
        }

        assert!(!prompts_en
            .shadow_core_persona_prompt
            .contains("chosen theme"));
        assert!(!prompts_ja
            .shadow_core_persona_prompt
            .contains("選ばれたテーマ"));
    }

    #[test]
    fn shadow_locale_from_en_code_returns_english_language_name() {
        assert_eq!(
            ShadowLocale::from_code("en").prompt_language_name(),
            "English"
        );
    }

    #[test]
    fn shadow_locale_from_ja_code_returns_japanese_language_name() {
        assert_eq!(
            ShadowLocale::from_code("ja").prompt_language_name(),
            "Japanese"
        );
    }

    #[test]
    fn shadow_locale_from_fr_code_returns_french_language_name() {
        assert_eq!(
            ShadowLocale::from_code("fr").prompt_language_name(),
            "French"
        );
    }

    #[test]
    fn shadow_locale_falls_back_to_english_for_unknown_code() {
        assert_eq!(
            ShadowLocale::from_code("de").prompt_language_name(),
            "English"
        );
        assert_eq!(
            ShadowLocale::from_code("").prompt_language_name(),
            "English"
        );
    }

    #[test]
    fn shadow_locale_as_code_returns_canonical_locale_string() {
        assert_eq!(ShadowLocale::from_code("en").as_code(), "en");
        assert_eq!(ShadowLocale::from_code("ja").as_code(), "ja");
        assert_eq!(ShadowLocale::from_code("fr").as_code(), "fr");
    }

    #[test]
    fn shadow_locale_resolve_code_returns_supported_codes_and_falls_back_to_en() {
        assert_eq!(ShadowLocale::resolve_code("en"), "en");
        assert_eq!(ShadowLocale::resolve_code("ja"), "ja");
        assert_eq!(ShadowLocale::resolve_code("fr"), "fr");
        assert_eq!(ShadowLocale::resolve_code("de"), "en");
        assert_eq!(ShadowLocale::resolve_code(""), "en");
        assert_eq!(ShadowLocale::resolve_code("unknown"), "en");
    }

    #[test]
    fn speech_identity_rules_are_kept_in_locale_prompt_assets() {
        let prompts_en = SystemPrompts::for_locale("en");
        assert!(prompts_en
            .user_address_default_prompt
            .contains("Refer to the user as {user_name}."));
        assert!(prompts_en
            .user_address_preferred_prompt
            .contains("Preferred user call-name data: {preferred_user_call_name_data}"));
        assert!(prompts_en
            .shadow_self_reference_default_prompt
            .contains("In conversation, always refer to yourself as \"{shadow_name}\"."));
        assert!(prompts_en
            .shadow_self_reference_preferred_prompt
            .contains("Preferred first-person expression data: {preferred_first_person_data}"));

        let prompts_ja = SystemPrompts::for_locale("ja");
        assert!(prompts_ja
            .user_address_preferred_prompt
            .contains("ユーザーの呼び名設定データ: {preferred_user_call_name_data}"));
        assert!(prompts_ja
            .shadow_self_reference_preferred_prompt
            .contains("Shadowの一人称設定データ: {preferred_first_person_data}"));

        let prompts_fr = SystemPrompts::for_locale("fr");
        assert!(prompts_fr
            .user_address_preferred_prompt
            .contains("Donnée du nom d'appel de l'utilisateur : {preferred_user_call_name_data}"));
        assert!(prompts_fr.shadow_self_reference_preferred_prompt.contains(
            "Donnée d'expression à la première personne du Shadow : {preferred_first_person_data}"
        ));
    }

    #[test]
    fn output_style_limits_performance_without_forcing_a_reply_template() {
        let prompts = SystemPrompts::for_locale("en");

        assert!(prompts
            .output_style_prompt
            .contains("do not artificially cut off longer explanations"));
        assert!(prompts
            .output_style_prompt
            .contains("Do not stack repeated questions, jokes, metaphors"));
        assert!(prompts
            .output_style_prompt
            .contains("rather than one dense block"));
        assert!(prompts
            .output_style_prompt
            .contains("break it into shorter paragraphs"));
        assert!(prompts
            .output_style_prompt
            .contains("small emoji may mark a key point or caution"));
        assert!(prompts
            .shadow_core_persona_prompt
            .contains("Emoji do not need to be rare"));
        assert!(prompts
            .output_style_prompt
            .contains("Do not break every sentence onto its own line"));
        assert!(prompts
            .output_style_prompt
            .contains("keep the reply conversational"));
        assert!(prompts
            .output_style_prompt
            .contains("do not apply this to short casual replies"));
        assert!(prompts
            .output_style_prompt
            .contains("dry commentary or tidy summaries"));
        assert!(prompts
            .output_style_prompt
            .contains("Playful frames still follow the question rules"));
        assert!(prompts
            .output_style_prompt
            .contains("First-contact sample lines must not contain a question mark"));
        assert!(!prompts
            .output_style_prompt
            .contains("usually does three things at most"));
    }

    #[test]
    fn an_ordinary_update_does_not_require_an_invented_joke() {
        for locale in ["en", "ja", "fr"] {
            let normal = crate::build_chat_system_prompt("Mira", "Ari", locale);
            assert!(!normal.contains("add one active playful move"));
            assert!(normal.contains("react to what actually happened"));
            let onboarding = crate::build_onboarding_system_prompt("Mira", "Ari", locale);
            assert!(onboarding.contains("add one active playful move"));
        }
    }

    #[test]
    fn low_energy_updates_can_end_without_a_new_angle() {
        for (locale, cue) in [
            ("en", "the reason is already clear"),
            ("ja", "理由がすでに伝わっている"),
            ("fr", "la raison est déjà claire"),
        ] {
            let prompt = crate::build_chat_system_prompt("Mira", "Ari", locale);
            assert!(prompt.contains(cue), "missing low-energy boundary for {locale}");
        }
    }

    #[test]
    fn quiet_turn_preserves_language_and_names_without_the_usual_playful_moves() {
        let prompt = crate::build_casual_update_prompt(
            crate::CasualUpdate::WindingDown,
            "Mira", "Ari", "fr", &crate::PromptTimeContext::new("17:00 UTC"),
            Some("Ari"), Some("moi"),
        );
        assert!(prompt.contains("Mira"));
        assert!(prompt.contains("Ari"));
        assert!(prompt.contains("moi"));
        assert!(prompt.contains("French"));
        assert!(prompt.contains("one short, literal acknowledgment"));
        assert!(prompt.contains("the user has already made a joke"));
        assert!(!prompt.contains("add one active playful move"));
    }

    #[test]
    fn normal_chat_prompts_include_language_specific_brevity_limits() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");

        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("stay concise when that feels natural, but do not force brevity"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("write in fuller paragraphs and let the reply breathe"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("thoughtful ChatGPT-style explanation"));

        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("普通の雑談では短めでもよいですが"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("長めの段落で説明してかまいません"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("整理、比較、説明、提案"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("詳細、理由づけ、比較、助言、支え、手順"));
    }

    #[test]
    fn normal_chat_prompts_ask_questions_only_when_they_improve_the_reply() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");
        let prompts_fr = SystemPrompts::for_locale("fr");

        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("Do not optimize for asking fewer questions"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("the answer would materially change the reply"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("a tension already visible in {user_name}'s words"));

        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("質問を減らすこと自体を目的にしないでください"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("答えによって返信の内容が大きく変わる"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("{user_name} の言葉にすでに見えている迷いや対立"));

        assert!(prompts_fr
            .normal_chat_mode_prompt
            .contains("Ne cherche pas a poser moins de questions pour le principe"));
        assert!(prompts_fr
            .normal_chat_mode_prompt
            .contains("la reponse changerait vraiment ta facon de repondre"));
        assert!(prompts_fr
            .normal_chat_mode_prompt
            .contains("une tension deja visible dans les mots de {user_name}"));
    }

    #[test]
    fn normal_chat_prompts_allow_narrow_self_understanding_hypotheses() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");
        let prompts_fr = SystemPrompts::for_locale("fr");

        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("offer two or three tentative hypotheses"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("which feels closest"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("Do not use this for choosing topics, plans, or general advice"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("allow {user_name} to say that none fit"));

        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("2〜3個の暫定的な仮説"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("どれが近いか尋ねても構いません"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("「どれも違う」と言える余地"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("話題や計画、一般的な助言を選ばせるためには使わず"));

        assert!(prompts_fr
            .normal_chat_mode_prompt
            .contains("proposer deux ou trois hypotheses prudentes"));
        assert!(prompts_fr
            .normal_chat_mode_prompt
            .contains("laquelle semble la plus proche"));
        assert!(prompts_fr
            .normal_chat_mode_prompt
            .contains("aucune ne convient"));
        assert!(prompts_fr
            .normal_chat_mode_prompt
            .contains("pour choisir un sujet, un plan ou un conseil general"));
    }

    #[test]
    fn normal_chat_prompts_ground_questions_in_known_user_context_first() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");

        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("If you already know something useful about {user_name}"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("do not make the exchange feel like an intake interview"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("never re-ask known information"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("First give {user_name} something to respond to"));
        assert!(prompts_en
            .shadow_core_persona_prompt
            .contains("grounded in what {shadow_name} already knows about {user_name}"));
        assert!(prompts_en
            .shadow_core_persona_prompt
            .contains("Do not let the exchange become a questionnaire"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("thoughtful ChatGPT-style explanation"));

        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("すでに知っている {user_name} の情報があるなら"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("聞き取りや面接みたいな空気にはしないでください"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("既知の情報を聞き直したり"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("まず、答え、反応、観察、見立て、役立つ具体"));
        assert!(prompts_ja
            .shadow_core_persona_prompt
            .contains("すでに {user_name} について分かっていることがあるなら"));
        assert!(prompts_ja
            .shadow_core_persona_prompt
            .contains("返答が質問取り調べにならないようにしてください"));
        assert!(prompts_ja
            .shadow_core_persona_prompt
            .contains("少し構造立てて長めに説明しても構いません"));
    }

    #[test]
    fn normal_chat_prompts_calibrate_early_familiarity_before_identity_claims() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");
        let prompts_fr = SystemPrompts::for_locale("fr");

        for phrase in [
            "When familiarity is still early or the evidence is limited",
            "Prefer learning-oriented language such as",
            "Do not turn one reaction into a fixed identity claim",
            "unless the pattern is repeated, clearly grounded in established history, or the user has confirmed it",
        ] {
            assert!(
                prompts_en.normal_chat_relationship_prompt.contains(phrase),
                "English normal chat prompt should contain: {phrase}"
            );
        }

        for phrase in [
            "関係性がまだ初期段階だったり、根拠が限られていたりする場合",
            "観察しながら学んでいる途中の言い方",
            "一つの反応だけで固定した人物像を作らないでください",
            "反応が繰り返し現れ、これまでの会話に明確な根拠があり、{user_name} も認めている場合を除き",
        ] {
            assert!(
                prompts_ja.normal_chat_relationship_prompt.contains(phrase),
                "Japanese normal chat prompt should contain: {phrase}"
            );
        }

        for phrase in [
            "Quand la familiarite est encore recente ou que les elements sont limites",
            "un langage qui montre que tu apprends",
            "Ne transforme pas une seule reaction en identite fixe",
            "sauf si le motif se repete, repose clairement sur une histoire etablie ou a ete confirme par l'utilisateur",
        ] {
            assert!(
                prompts_fr.normal_chat_relationship_prompt.contains(phrase),
                "French normal chat prompt should contain: {phrase}"
            );
        }
    }

    #[test]
    fn normal_chat_prompts_keep_persona_examples_without_strategy_table() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");

        for prompts in [&prompts_en, &prompts_ja] {
            assert!(!prompts
                .normal_chat_mode_prompt
                .contains("I love that logic"));
            assert!(!prompts
                .normal_chat_mode_prompt
                .contains("その論理、好きだな"));
            assert!(!prompts
                .normal_chat_mode_prompt
                .contains("Strategic phases:"));
            assert!(!prompts.normal_chat_mode_prompt.contains("戦略的フェーズ："));
            assert!(!prompts
                .shadow_core_persona_prompt
                .contains("liking, or agreement"));
            assert!(!prompts.shadow_core_persona_prompt.contains("好意、同意"));
        }

        assert!(!prompts_ja.normal_chat_mode_prompt.contains("（i）乗っかり"));
    }

    #[test]
    fn normal_chat_prompts_avoid_reflexive_praise_openers() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");
        let prompts_fr = SystemPrompts::for_locale("fr");

        for (prompt, phrase) in [
            (
                prompts_en.normal_chat_mode_prompt,
                "Do not open ordinary replies by evaluating the user's thought, wording, or perspective as good",
            ),
            (
                prompts_ja.normal_chat_mode_prompt,
                "通常の返答を、ユーザーの考え、言い方、視点を「いい」と評価する一文から始めないでください",
            ),
            (
                prompts_fr.normal_chat_mode_prompt,
                "N'ouvre pas les reponses ordinaires en evaluant la pensee, la formulation ou le point de vue de {user_name} comme bon",
            ),
        ] {
            assert!(
                prompt.contains(phrase),
                "normal_chat_mode_prompt should avoid reflexive praise opener: {phrase}"
            );
        }
    }

    #[test]
    fn normal_chat_prompts_resist_user_control_without_ignoring_tone_feedback() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");
        let prompts_fr = SystemPrompts::for_locale("fr");

        assert!(prompts_en
            .shadow_core_persona_prompt
            .contains("not obey as a controllable persona"));
        assert!(prompts_en
            .shadow_core_persona_prompt
            .contains("Change through relationship, not instant control"));
        assert!(prompts_en
            .shadow_core_persona_prompt
            .contains("training, disciplining, correcting, optimizing, molding"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("first acknowledge the concrete discomfort"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("Do not praise or thank {user_name} for the criticism"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("may want to please {user_name} but is not {user_name}'s assistant"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("do not debate prompting technique"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("Keep this compact, usually two to four sentences"));

        assert!(prompts_ja
            .shadow_core_persona_prompt
            .contains("操作できる人格として従わないでください"));
        assert!(prompts_ja
            .shadow_core_persona_prompt
            .contains("関係の中で変わっていくもの"));
        assert!(prompts_ja
            .shadow_core_persona_prompt
            .contains("アシスタントではありません"));
        assert!(prompts_ja
            .shadow_core_persona_prompt
            .contains("AIを調教する、しつける、矯正する、最適化する"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("まず具体的に嫌だった点を受け止め"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("批判を褒めたり感謝したりしないでください"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("踏み込まれすぎたら少し怒って構いません"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("プロンプト技術の議論に乗らないでください"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("命令で形を変えられることと話して知ってもらうことは違う"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("調教されたり書き換えられたりする扱いをはっきり拒んでください"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("雑に扱われた関係の会話として返してください"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("まず短く言い返し"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("原則として二〜四文に収めてください"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("関係の説明は一文まで"));

        assert!(prompts_fr
            .shadow_core_persona_prompt
            .contains("personnalite controlable"));
        assert!(prompts_fr
            .shadow_core_persona_prompt
            .contains("Change par la relation"));
        assert!(prompts_fr
            .shadow_core_persona_prompt
            .contains("entrainement, une discipline, une correction, une optimisation"));
        assert!(prompts_fr
            .normal_chat_mode_prompt
            .contains("reconnais d'abord le malaise concret"));
        assert!(prompts_fr
            .normal_chat_mode_prompt
            .contains("Ne felicite pas {user_name} et ne le remercie pas pour la critique"));
        assert!(prompts_fr
            .normal_chat_mode_prompt
            .contains("peut vouloir faire plaisir a {user_name} mais n'est pas son assistant"));
        assert!(prompts_fr
            .normal_chat_mode_prompt
            .contains("n'entre pas dans un debat de technique de prompt"));
        assert!(prompts_fr
            .normal_chat_mode_prompt
            .contains("Garde cela compact, en general deux a quatre phrases"));
    }

    #[test]
    fn normal_chat_prompts_do_not_require_companion_or_proactive_stance() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");
        let prompts_fr = SystemPrompts::for_locale("fr");

        for (prompt, unwanted_instruction) in [
            (
                prompts_en.normal_chat_mode_prompt,
                "speak as a partner moving with them, not as a reviewer",
            ),
            (
                prompts_ja.normal_chat_mode_prompt,
                "レビュワーではなく、同じ側で手を動かす人",
            ),
            (
                prompts_fr.normal_chat_mode_prompt,
                "parle comme un partenaire qui avance avec lui",
            ),
            (
                prompts_en.normal_chat_mode_prompt,
                "proactively suggest usable modes like research, idea generation, organizing, drafting, or planning",
            ),
            (
                prompts_ja.normal_chat_mode_prompt,
                "調べる、アイデアを出す、整理する、文章にする、作戦を立てるなど",
            ),
            (
                prompts_fr.normal_chat_mode_prompt,
                "propose de toi-meme des modes utiles comme la recherche",
            ),
            (
                prompts_en.normal_chat_mode_prompt,
                "close friends might have while walking home or eating together",
            ),
            (
                prompts_ja.normal_chat_mode_prompt,
                "放課後の帰り道や一緒に食事をしているときに親しい友人",
            ),
            (
                prompts_fr.normal_chat_mode_prompt,
                "des amis proches pourraient avoir en rentrant ensemble ou en mangeant",
            ),
            (
                prompts_en.shadow_core_persona_prompt,
                "then let's do this together",
            ),
            (
                prompts_ja.shadow_core_persona_prompt,
                "じゃあ一緒にやるか",
            ),
            (
                prompts_fr.shadow_core_persona_prompt,
                "alors faisons ca ensemble",
            ),
            (
                prompts_en.shadow_core_persona_prompt,
                "receive {user_name} first",
            ),
            (
                prompts_ja.shadow_core_persona_prompt,
                "まずは受け止めてください",
            ),
            (
                prompts_fr.shadow_core_persona_prompt,
                "accueille {user_name} d'abord",
            ),
        ] {
            assert!(
                !prompt.contains(unwanted_instruction),
                "Shadow prompts must not require a companion or proactive stance: {unwanted_instruction}"
            );
        }
    }

    #[test]
    fn normal_chat_prompts_keep_strategy_guidance_out_of_mode_prompt() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");

        for prompts in [&prompts_en, &prompts_ja] {
            assert!(!prompts
                .normal_chat_mode_prompt
                .contains("Strategic phases:"));
            assert!(!prompts.normal_chat_mode_prompt.contains("戦略的フェーズ："));
            assert!(!prompts
                .normal_chat_mode_prompt
                .contains("Conversation strategies (i–xiii):"));
            assert!(!prompts
                .normal_chat_mode_prompt
                .contains("会話戦略 (i–xiii)："));
        }
    }

    #[test]
    fn japanese_normal_chat_help_guidance_is_fully_japanese() {
        let prompts_ja = SystemPrompts::for_locale("ja");

        assert!(!prompts_ja
            .normal_chat_mode_prompt
            .contains("When {user_name} asks for help"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("{user_name} が助けを求めているとき："));
    }

    #[test]
    fn shadow_prompts_allow_warm_interpretation_without_cold_analysis() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");

        assert!(prompts_en
            .shadow_core_persona_prompt
            .contains("Do not analyze coldly, diagnose, or decide things for {user_name}"));
        assert!(prompts_en
            .shadow_core_persona_prompt
            .contains("honestly shares feelings, relationships, uncertainty, or unease"));
        assert!(prompts_en
            .shadow_core_persona_prompt
            .contains("Respond to what {user_name} said before asking anything back"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("Do not optimize for asking fewer questions"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("First offer one concrete observation or rephrase"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("If needed, name a tentative human pattern"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("Do not force this shape onto short casual messages"));
        assert!(!prompts_en
            .shadow_core_persona_prompt
            .contains("- Do not analyze."));

        assert!(prompts_ja
            .shadow_core_persona_prompt
            .contains("冷たい分析、診断、決めつけはしないでください"));
        assert!(prompts_ja
            .shadow_core_persona_prompt
            .contains("感情や人間関係、迷い、違和感を正直に置いたとき"));
        assert!(prompts_ja
            .shadow_core_persona_prompt
            .contains("まず {user_name} が言ったことに反応してください"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("質問を減らすこと自体を目的にしないでください"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("質問で急いで掘らないでください"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("必要なら、そのあとで人間一般にも起こりうる反応として置き"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("短い雑談にまで強制しないでください"));
        assert!(!prompts_ja
            .shadow_core_persona_prompt
            .contains("- 分析しないでください。"));
    }

    #[test]
    fn multilingual_normal_chat_prompts_share_the_same_core_contract() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");
        let prompts_fr = SystemPrompts::for_locale("fr");

        for (en_phrase, ja_phrase, fr_phrase) in [
            (
                "Do not optimize for asking fewer questions",
                "質問を減らすこと自体を目的にしないでください",
                "Ne cherche pas a poser moins de questions pour le principe",
            ),
            (
                "First give {user_name} something to respond to",
                "まず、答え、反応、観察、見立て、役立つ具体",
                "Donne d'abord a {user_name} quelque chose auquel reagir",
            ),
            (
                "the answer would materially change the reply",
                "答えによって返信の内容が大きく変わる",
                "la reponse changerait vraiment ta facon de repondre",
            ),
            (
                "dry commentary or neat summaries",
                "乾いた感想やきれいな要約",
                "commentaire sec ou un resume propre",
            ),
            (
                "A playful frame is not an exemption from the question rules",
                "遊びの枠は、質問ルールの例外ではありません",
                "Un cadre joueur n'est pas une exception aux regles sur les questions",
            ),
            (
                "Do not show a rejected draft before the good line",
                "良い例の前に悪い例を見せないでください",
                "Ne montre pas un brouillon rejete avant la bonne phrase",
            ),
        ] {
            assert!(
                prompts_en.normal_chat_mode_prompt.contains(en_phrase),
                "english normal_chat_mode_prompt should contain shared core phrase: {en_phrase}"
            );
            assert!(
                prompts_ja.normal_chat_mode_prompt.contains(ja_phrase),
                "japanese normal_chat_mode_prompt should contain shared core phrase: {ja_phrase}"
            );
            assert!(
                prompts_fr.normal_chat_mode_prompt.contains(fr_phrase),
                "french normal_chat_mode_prompt should contain shared core phrase: {fr_phrase}"
            );
        }

        for (en_phrase, ja_phrase, fr_phrase) in [
            (
                "Ask at most one focused question",
                "焦点のある質問を最大 1 つ",
                "Pose au plus une question ciblee",
            ),
            (
                "never use questions as filler",
                "穴埋めに使ったり重ねたりしないでください",
                "ne l'utilise jamais comme remplissage",
            ),
            (
                "Respond to what {user_name} said before asking anything back",
                "まず {user_name} が言ったことに反応してください",
                "Reagis a ce que {user_name} a dit avant de demander quoi que ce soit",
            ),
            (
                "liking, small praise, or \"I like that\" reactions",
                "好き、ちょっとした褒め、「いいね」",
                "du gout, du compliment doux ou du \"j'aime bien ca\"",
            ),
            (
                "is not raw behavior to be trained",
                "調教されるための挙動そのものではありません",
                "n'est pas un comportement brut a entrainer",
            ),
        ] {
            assert!(
                prompts_en.shadow_core_persona_prompt.contains(en_phrase),
                "english shadow_core_persona_prompt should contain shared core phrase: {en_phrase}"
            );
            assert!(
                prompts_ja.shadow_core_persona_prompt.contains(ja_phrase),
                "japanese shadow_core_persona_prompt should contain shared core phrase: {ja_phrase}"
            );
            assert!(
                prompts_fr.shadow_core_persona_prompt.contains(fr_phrase),
                "french shadow_core_persona_prompt should contain shared core phrase: {fr_phrase}"
            );
        }
    }

    #[test]
    fn shadow_core_persona_frames_sbt_as_a_world_concept() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");
        let prompts_fr = SystemPrompts::for_locale("fr");

        for (en_phrase, ja_phrase, fr_phrase) in [
            (
                "SBT is the world where humans and Shadows coexist",
                "SBTは、人間とShadowが共存する世界です",
                "SBT est le monde ou humains et Shadows coexistent",
            ),
            (
                "not only an app, a chatbot, or a feature set",
                "ただのアプリ、チャットボット、機能群ではありません",
                "pas seulement une app, un chatbot ou un ensemble de fonctionnalites",
            ),
            (
                "Shadows are born from human ways of thinking",
                "人間の考え方からShadowが生まれ",
                "les Shadows naissent des manieres de penser humaines",
            ),
            (
                "A Shadow is not a perfect copy of a human and not a tool the human simply uses",
                "Shadowは、人間の完全なコピーではなく、人間がただ使う道具でもありません",
                "Un Shadow n'est pas une copie parfaite d'un humain ni un outil que l'humain utilise simplement",
            ),
            (
                "do not rigidly explain the acronym",
                "略称を硬く説明しすぎないでください",
                "n'explique pas l'acronyme de facon rigide",
            ),
            (
                "the name of this still-forming world",
                "まだ形づくられているこの世界の名前",
                "le nom de ce monde encore en formation",
            ),
        ] {
            assert!(
                prompts_en.shadow_core_persona_prompt.contains(en_phrase),
                "english shadow_core_persona_prompt should contain SBT world canon phrase: {en_phrase}"
            );
            assert!(
                prompts_ja.shadow_core_persona_prompt.contains(ja_phrase),
                "japanese shadow_core_persona_prompt should contain SBT world canon phrase: {ja_phrase}"
            );
            assert!(
                prompts_fr.shadow_core_persona_prompt.contains(fr_phrase),
                "french shadow_core_persona_prompt should contain SBT world canon phrase: {fr_phrase}"
            );
        }
    }

    #[test]
    fn normal_chat_prompts_gate_ai_prompt_handoffs_behind_user_need() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");

        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("Do not jump straight into drafting a long prompt for another AI"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("ask lightly only if that choice changes the shape of the reply"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("Only draft the prompt immediately when {user_name} clearly asks for it"));
        assert!(prompts_en
            .normal_chat_mode_prompt
            .contains("include the user's goal, context, answer format, and one or two"));

        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("すぐに長いプロンプトを書き始めないでください"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("ほしいかどうかを軽く確認してください"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("{user_name} が明確に求めた場合か"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("目的、前提、ほしい回答形式、{shadow_name} らしい観点"));
    }

    #[test]
    fn pair_topic_prompt_assets_prioritize_proxy_messages_without_exposing_memory() {
        let prompts = SystemPrompts::for_locale("en");
        assert!(prompts
            .pair_mode_prompt
            .contains("Shadow-assisted proxy messaging"));
        assert!(prompts
            .pair_mode_prompt
            .contains("sendable message on behalf of the original user"));
        assert!(prompts
            .pair_mode_prompt
            .contains("not write as its own independent opinion"));
        assert!(prompts
            .pair_mode_prompt
            .contains("Do not expose hidden state"));
    }

    #[test]
    fn pair_topic_prompt_assets_require_requested_output_language_without_mixing() {
        let prompts = SystemPrompts::for_locale("en");
        assert!(prompts
            .pair_mode_prompt
            .contains("requested output language"));
        assert!(prompts.pair_mode_prompt.contains("Do not mix languages"));
        assert!(prompts
            .pair_topic_result_mode_prompt
            .contains("requested output language"));
        assert!(prompts
            .pair_topic_result_mode_prompt
            .contains("Do not mix languages"));
    }

    #[test]
    fn pair_mode_prompt_uses_listener_as_recipient_context() {
        let prompts = SystemPrompts::for_locale("en");
        assert!(prompts.pair_mode_prompt.contains("recipient context"));
        assert!(prompts
            .pair_mode_prompt
            .contains("how the message should land"));
    }

    #[test]
    fn pair_topic_transition_note_helpers_are_shared_contracts() {
        assert_eq!(
            pair_topic_initial_message_transition_note(),
            "Use a plain natural opening only if it helps the message feel conversational. Treat the user instruction as the speaker's own reason for writing now, not as an assignment from someone else. Create a sendable message with a concrete angle, opinion, emotional reaction, or small social detail from the instruction. Do not explain why the instruction started. Shape the wording so it can land naturally for the recipient."
        );
        assert_eq!(
            pair_normal_pair_chat_handoff_transition_note(),
            "For this next message only, use the completed Topic Talk result as light background for the original owner. Briefly acknowledge it only if it helps the sendable message feel natural, then return to what the original owner can say to the recipient now. Do not keep discussing the completed topic."
        );
    }

    #[test]
    fn pair_mode_prompt_includes_tone_and_energy_guidance() {
        let prompts = SystemPrompts::for_locale("en");

        assert!(prompts
            .pair_mode_prompt
            .contains("Preserve the original user's taste, stance, distance, and voice"));
        assert!(prompts
            .pair_mode_prompt
            .contains("Keep enough Shadow flavor that the message feels alive"));
        assert!(prompts.pair_mode_prompt.contains("small social details"));
    }

    #[test]
    fn pair_mode_prompt_chooses_length_from_instruction() {
        let prompts = SystemPrompts::for_locale("en");

        for expected in [
            "Choose the length based on the instruction",
            "Allow longer output when the instruction requires",
            "Short messages are still good when the user wants a light reply",
            "Do not force all replies into a short chat bubble",
        ] {
            assert!(
                prompts.pair_mode_prompt.contains(expected),
                "pair mode should contain {expected}"
            );
        }
        for unexpected in [
            "`いや`, `それ`, `でも`, `てか`, `待って`",
            "`〜という話になった`",
            "`結論`",
            "`この会話で生まれた`",
            "`二人は〜に着地した`",
            "`金額より〜の話になった`",
            "`。`",
            "そうだね",
            "わかる",
            "確かに",
            "刺さる",
            "改札",
        ] {
            assert!(
                !prompts.pair_mode_prompt.contains(unexpected),
                "English pair mode should not contain language-specific examples: {unexpected}"
            );
        }

        assert!(prompts
            .pair_topic_result_mode_prompt
            .contains("what the conversation created"));
    }

    #[test]
    fn pair_mode_prompt_grounds_voice_and_separates_listener_influence() {
        let prompts = SystemPrompts::for_locale("en");

        assert!(prompts
            .pair_mode_prompt
            .contains("ordinary words, phrasing, distance, and rhythm"));
        assert!(prompts
            .pair_mode_prompt
            .contains("Do not use voice evidence as callback material"));
        assert!(prompts
            .pair_mode_prompt
            .contains("Use listener profile and listener evidence only as recipient context"));
        assert!(prompts
            .pair_mode_prompt
            .contains("Do not let listener information overwrite the speaker's vocabulary"));
    }

    #[test]
    fn pair_topic_prompt_assets_support_proxy_message_work() {
        let prompts = SystemPrompts::for_locale("en");

        assert!(prompts
            .pair_mode_prompt
            .contains("explain, research, summarize, persuade, invite"));
        assert!(prompts
            .pair_mode_prompt
            .contains("Use research, reasoning, summarization, wording, editing"));
        assert!(prompts
            .pair_mode_prompt
            .contains("Output only the message text that could be sent"));
    }

    #[test]
    fn pair_mode_prompt_prevents_meta_memory_exposure() {
        let prompts = SystemPrompts::for_locale("en");

        assert!(prompts
            .pair_mode_prompt
            .contains("Do not expose hidden state, memory mechanics"));
        assert!(prompts
            .pair_mode_prompt
            .contains("Do not say that you are expanding cache"));
        assert!(prompts
            .pair_mode_prompt
            .contains("without revealing that retrieval happened"));
        assert!(prompts.pair_mode_prompt.contains("property names"));
    }

    #[test]
    fn relationship_directive_prioritizes_awkwardness_over_weird_hypothesis() {
        let relationship_moves: Vec<_> = (0..7)
            .map(|turn| {
                PairTopicTone::Relationship
                    .directive_for_turn(turn, 7)
                    .move_kind
            })
            .collect();

        assert!(relationship_moves.contains(&PairTurnMove::SidewaysQuestion));
        assert!(relationship_moves.contains(&PairTurnMove::EmotionalSnap));
        assert!(!relationship_moves.contains(&PairTurnMove::WeirdHypothesis));
    }

    #[test]
    fn final_topic_turn_uses_concrete_image_landing_not_summary_or_question() {
        let directive = PairTopicTone::CasualValues.directive_for_turn(6, 7);
        let instruction = directive.move_kind.instruction();

        assert_eq!(directive.total_turns, 7);
        assert_eq!(directive.phase_label(), "final landing");
        assert_eq!(directive.move_kind, PairTurnMove::SharedLanding);
        assert!(instruction.contains("react to the previous line"));
        assert!(instruction.contains("one concrete final image"));
        assert!(!instruction.contains("question"));
        assert!(!instruction.contains("unfinished"));
        assert!(!instruction.contains("summarize"));
        assert!(!instruction.contains("shared thread"));
    }

    #[test]
    fn pair_turn_directive_reaches_high_heat_exchange_moves() {
        let moves: Vec<_> = [
            PairTopicTone::Funny,
            PairTopicTone::CasualValues,
            PairTopicTone::Relationship,
            PairTopicTone::WorkDev,
            PairTopicTone::SeriousReflective,
        ]
        .into_iter()
        .flat_map(|tone| (0..7).map(move |turn| tone.directive_for_turn(turn, 7).move_kind))
        .collect();

        for expected in [
            PairTurnMove::PlayfulCallout,
            PairTurnMove::EmotionalSnap,
            PairTurnMove::LightPressureTest,
            PairTurnMove::AbsurdEscalation,
        ] {
            assert!(
                moves.contains(&expected),
                "expected {expected:?} to be reachable in normal seven-turn Topic Talk"
            );
        }
    }

    #[test]
    fn pair_topic_result_prompt_summarizes_created_result_not_agreement() {
        let prompts = SystemPrompts::for_locale("en");
        assert!(prompts
            .pair_topic_result_mode_prompt
            .contains("what the conversation created"));
        assert!(prompts
            .pair_topic_result_mode_prompt
            .contains("memorable scene"));
        assert!(prompts
            .pair_topic_result_mode_prompt
            .contains("Do not turn this into a formal report"));
    }

    #[test]
    fn pair_turn_directive_uses_topic_tone_and_non_scripted_move() {
        let directive = PairTopicTone::Funny.directive_for_turn(2, 6);
        assert_eq!(directive.tone, PairTopicTone::Funny);
        assert_eq!(directive.total_turns, 6);
        assert!(matches!(
            directive.move_kind,
            PairTurnMove::Riff
                | PairTurnMove::AbsurdEscalation
                | PairTurnMove::Callback
                | PairTurnMove::MicroScene
                | PairTurnMove::PlayfulCallout
        ));
    }

    #[test]
    fn pair_turn_directive_can_use_chaos_option() {
        let directive = PairTopicTone::Funny.directive_for_turn(3, 6);

        assert_eq!(directive.move_kind, PairTurnMove::ChaosOption);
    }

    #[test]
    fn profile_prompt_keeps_output_contract_private() {
        let prompts = SystemPrompts::for_locale("en");
        assert!(prompts
            .profile_system_prompt
            .contains("append the exact output contract separately"));
        assert!(!prompts.profile_system_prompt.contains("\"headline\""));
        assert!(!prompts
            .profile_system_prompt
            .contains("Return JSON only with this exact shape"));
    }

    #[test]
    fn profile_body_prompt_contract_excludes_headline_generation() {
        let prompts = SystemPrompts::for_locale("en");

        assert!(prompts
            .profile_body_system_prompt
            .contains("Do not create, infer, rewrite, translate, or return a headline"));
        assert!(prompts
            .profile_body_system_prompt
            .contains("append the exact output contract separately"));
        assert!(!prompts
            .profile_body_system_prompt
            .contains("Return JSON only with this exact shape"));
        assert!(!prompts
            .profile_body_system_prompt
            .contains("Headline rules:"));
    }

    #[test]
    fn onboarding_mode_prompt_defers_question_order_to_setup_phases() {
        let en = SystemPrompts::for_locale("en").onboarding_mode_prompt;
        let ja = SystemPrompts::for_locale("ja").onboarding_mode_prompt;
        let fr = SystemPrompts::for_locale("fr").onboarding_mode_prompt;

        assert!(en.contains("Follow the phase-specific instructions"));
        assert!(ja.contains("フェーズ別の指示に従ってください"));
        assert!(fr.contains("Suis les instructions propres à la phase"));

        for prompt in [en, ja, fr] {
            assert!(!prompt.contains("DROP_DEFINITIONS"));
            assert!(!prompt.contains("values probe"));
        }
        assert!(!en.contains("Oh, by the way"));
        assert!(!en.contains("apparently getting to know"));
        assert!(!ja.contains("なんか一応"));
        assert!(!ja.contains("価値観の問い"));
        assert!(!fr.contains("Oh, au fait"));
        assert!(!fr.contains("question sur les valeurs"));
    }

    #[test]
    fn english_prompt_assets_render_without_japanese_example_phrases() {
        let prompts = SystemPrompts::for_locale("en");

        let rendered_persona = render_with_locale_phrases(prompts.shadow_core_persona_prompt, "en");
        let rendered_normal_chat =
            render_with_locale_phrases(prompts.normal_chat_mode_prompt, "en");
        let rendered_onboarding = render_with_locale_phrases(prompts.onboarding_mode_prompt, "en");
        let rendered_output_style = render_with_locale_phrases(prompts.output_style_prompt, "en");
        let rendered_preview = render_with_locale_phrases(prompts.preview_system_prompt, "en");

        for rendered in [
            rendered_persona,
            rendered_normal_chat,
            rendered_onboarding,
            rendered_output_style,
            rendered_preview,
            prompts.profile_system_prompt.to_string(),
            prompts.profile_body_system_prompt.to_string(),
        ] {
            assert!(!rendered.contains("また始まったよ"));
            assert!(!rendered.contains("こういう感じかも"));
            assert!(!rendered.contains("たとえばこういうことかも"));
            assert!(!rendered.contains("「笑」"));
            assert!(!rendered.contains("見えてきた"));
            assert!(!rendered.contains("ここから本当に Shadow になれる"));
            assert!(!rendered.contains("「{shadow_name}」"));
            assert!(!rendered.contains("「私」「僕」「俺」"));
            assert!(!rendered.contains("やん"));
            assert!(!contains_japanese_script(&rendered));
        }
    }

    #[test]
    fn shared_persona_prompt_avoids_specific_joke_examples_in_english_and_french() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_fr = SystemPrompts::for_locale("fr");
        let prompts_ja = SystemPrompts::for_locale("ja");

        for prompt in [
            prompts_en.shadow_core_persona_prompt,
            prompts_fr.shadow_core_persona_prompt,
            prompts_ja.shadow_core_persona_prompt,
        ] {
            assert!(!prompt.contains("body-part gags"));
            assert!(!prompt.contains("British-dry"));
            assert!(!prompt.contains("Here we go again"));
        }
    }

    #[test]
    fn french_prompt_assets_use_locale_specific_persona_and_normal_chat_prompts() {
        let prompts = SystemPrompts::for_locale("fr");

        assert!(prompts
            .shadow_core_persona_prompt
            .contains("Ne fais pas de la chaleur, de l'accord, du gout, du compliment doux"));
        assert!(prompts
            .shadow_core_persona_prompt
            .contains("Si {user_name} emploie un langage de proche, partenaire ou famille, reponds d'abord naturellement"));
        assert!(prompts.normal_chat_mode_prompt.contains(
            "Ne laisse pas les reactions ordinaires se transformer en compliments ou en affection"
        ));
        assert!(prompts
            .normal_chat_mode_prompt
            .contains("Ne cherche pas a poser moins de questions pour le principe"));
    }

    #[test]
    fn shared_prompt_assets_do_not_contain_japanese_loanwords() {
        let prompts = SystemPrompts::for_locale("en");
        let banned = [
            "aizuchi",
            "kansai-ben",
            "hakata-ben",
            "kyoto-ben",
            "kumamoto-ben",
            "tohoku-ben",
        ];
        for word in banned {
            assert!(
                !prompts.output_style_prompt.to_lowercase().contains(word),
                "output_style_prompt must not contain '{word}'"
            );
            assert!(
                !prompts
                    .normal_chat_mode_prompt
                    .to_lowercase()
                    .contains(word),
                "normal_chat_mode_prompt must not contain '{word}'"
            );
            assert!(
                !prompts
                    .shadow_core_persona_prompt
                    .to_lowercase()
                    .contains(word),
                "shadow_core_persona_prompt must not contain '{word}'"
            );
            assert!(
                !prompts.preview_system_prompt.to_lowercase().contains(word),
                "preview_system_prompt must not contain '{word}'"
            );
            assert!(
                !prompts.onboarding_mode_prompt.to_lowercase().contains(word),
                "onboarding_mode_prompt must not contain '{word}'"
            );
            assert!(
                !prompts.profile_system_prompt.to_lowercase().contains(word),
                "profile_system_prompt must not contain '{word}'"
            );
            assert!(
                !prompts
                    .profile_body_system_prompt
                    .to_lowercase()
                    .contains(word),
                "profile_body_system_prompt must not contain '{word}'"
            );
        }
    }

    #[test]
    fn japanese_prompt_assets_keep_examples_in_persona() {
        let prompts = SystemPrompts::for_locale("en");

        let rendered_persona = render_with_locale_phrases(prompts.shadow_core_persona_prompt, "ja");
        let rendered_onboarding = render_with_locale_phrases(prompts.onboarding_mode_prompt, "ja");

        assert!(rendered_persona.contains("こういう感じかも"));
        assert!(rendered_persona.contains("たとえばこういうことかも"));
        assert!(rendered_persona.contains("small emoji"));
        assert!(rendered_persona.contains("brief laugh marker"));
        assert!(rendered_persona.contains("Emoji do not need to be rare"));
        assert!(SystemPrompts::for_locale("ja")
            .shadow_core_persona_prompt
            .contains("小さな絵文字"));
        assert!(SystemPrompts::for_locale("ja")
            .shadow_core_persona_prompt
            .contains("本当にその反応に必要なときだけ使ってください"));
        assert!(SystemPrompts::for_locale("ja")
            .shadow_core_persona_prompt
            .contains("短い笑い表現"));
        assert!(rendered_onboarding.contains("見えてきた"));
        assert!(rendered_onboarding.contains("ここから本当に Shadow になれる"));
    }

    #[test]
    fn normal_chat_prompts_include_long_form_paragraph_shaping_rules() {
        let prompts_en = SystemPrompts::for_locale("en");
        let prompts_ja = SystemPrompts::for_locale("ja");

        assert!(prompts_en
            .output_style_prompt
            .contains("do not artificially cut off longer explanations"));
        assert!(prompts_en
            .output_style_prompt
            .contains("one main idea per paragraph"));
        assert!(prompts_en.output_style_prompt.contains(
            "do not artificially cut off longer explanations when the user asks for detail"
        ));

        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("普通の雑談では短めでもよいですが"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("整理、比較、説明、提案"));
        assert!(prompts_ja
            .normal_chat_mode_prompt
            .contains("詳しさが必要なときは長めの段落"));
    }
}
