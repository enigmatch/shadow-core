//! Shared system prompt builders.
//!
//! **Ownership boundary:** This module owns prompt builders that have no dependency on
//! application-layer code (database models, OpenAI schemas, service state machines, or
//! app-specific persistence). These builders compose locale-aware system prompts from
//! `SystemPrompts`, `LocalePhrases`, `ShadowLocale`, and `PromptTemplate` — all of which
//! live in shadow-core — and are safe to reuse across future client crates.
//!
//! Prompt builders that depend on database models, app-specific constants (e.g. reflection
//! weights), onboarding state machines, or provider schemas belong in the application crate
//! under `src/data/shadow_prompts/`.

use chrono::{DateTime, Utc};

use crate::localized::Localized;
use crate::{LocalePhrases, PromptTemplate, ShadowLocale, SystemPrompts};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptTimeContext {
    current_time: String,
    now: Option<DateTime<Utc>>,
}

impl PromptTimeContext {
    pub fn new(current_time: impl Into<String>) -> Self {
        Self {
            current_time: current_time.into(),
            now: None,
        }
    }

    fn with_datetime(current_time: impl Into<String>, now: DateTime<Utc>) -> Self {
        Self {
            current_time: current_time.into(),
            now: Some(now),
        }
    }

    pub fn now_utc() -> Self {
        Self::from_utc_datetime(Utc::now())
    }

    pub fn from_utc_datetime(now: DateTime<Utc>) -> Self {
        Self::with_datetime(
            format!(
                "UTC: {}; user timezone: UTC",
                now.format("%Y-%m-%d %H:%M:%S UTC")
            ),
            now,
        )
    }

    pub fn now_for_timezone(time_zone: &str) -> Self {
        Self::from_utc_datetime_and_timezone(Utc::now(), time_zone)
    }

    pub fn from_utc_datetime_and_timezone(now: DateTime<Utc>, time_zone: &str) -> Self {
        let trimmed_time_zone = time_zone.trim();
        let Ok(parsed_time_zone) = trimmed_time_zone.parse::<chrono_tz::Tz>() else {
            return Self::from_utc_datetime(now);
        };
        if parsed_time_zone == chrono_tz::UTC {
            return Self::from_utc_datetime(now);
        }

        let local_time = now.with_timezone(&parsed_time_zone);
        Self::with_datetime(
            format!(
                "UTC: {}\nUser local time: {}\nUser timezone: {}",
                now.format("%Y-%m-%d %H:%M:%S UTC"),
                local_time.format("%Y-%m-%d %H:%M:%S %Z"),
                trimmed_time_zone
            ),
            now,
        )
    }

    pub fn with_last_interaction_at(mut self, last_interaction_at: Option<DateTime<Utc>>) -> Self {
        if let (Some(now), Some(last)) = (self.now, last_interaction_at) {
            let elapsed = now.signed_duration_since(last);
            self.current_time = format!(
                "{}\n{}",
                self.current_time,
                format_elapsed_time_note(elapsed)
            );
        }
        self
    }

    pub fn current_time(&self) -> &str {
        &self.current_time
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElapsedTimeNote(chrono::Duration);

impl ElapsedTimeNote {
    #[must_use]
    pub fn new(elapsed: chrono::Duration) -> Self {
        Self(elapsed)
    }

    #[must_use]
    pub fn render_prompt_note(self) -> String {
        let total_seconds = self.0.num_seconds().max(0);
        let hours = total_seconds / 3600;
        let days = hours / 24;

        match (days, hours) {
            (d, _) if d >= 2 => format!("Time since last interaction: {d} days"),
            (1, _) => "Time since last interaction: 1 day".to_string(),
            (_, h) if h >= 2 => format!("Time since last interaction: {h} hours"),
            (_, 1) => "Time since last interaction: 1 hour".to_string(),
            _ => "Time since last interaction: less than an hour".to_string(),
        }
    }
}

fn format_elapsed_time_note(elapsed: chrono::Duration) -> String {
    ElapsedTimeNote::new(elapsed).render_prompt_note()
}

pub fn requested_output_language(locale: &str) -> &'static str {
    ShadowLocale::from_code(ShadowLocale::resolve_code(locale)).prompt_language_name()
}

pub fn profile_system_prompt(locale: &str) -> &'static str {
    SystemPrompts::for_locale(locale).profile_system_prompt
}

pub fn profile_body_system_prompt(locale: &str) -> &'static str {
    SystemPrompts::for_locale(locale).profile_body_system_prompt
}

pub fn pair_topic_result_mode_prompt(locale: &str) -> &'static str {
    SystemPrompts::for_locale(locale).pair_topic_result_mode_prompt
}

pub fn build_chat_system_prompt(shadow_name: &str, user_name: &str, locale: &str) -> String {
    build_chat_system_prompt_with_time_context(
        shadow_name,
        user_name,
        locale,
        &PromptTimeContext::now_utc(),
    )
}

pub fn build_chat_system_prompt_with_current_time(
    shadow_name: &str,
    user_name: &str,
    locale: &str,
    current_time: &str,
) -> String {
    build_chat_system_prompt_with_time_context(
        shadow_name,
        user_name,
        locale,
        &PromptTimeContext::new(current_time),
    )
}

pub fn build_chat_system_prompt_with_time_context(
    shadow_name: &str,
    user_name: &str,
    locale: &str,
    time_context: &PromptTimeContext,
) -> String {
    build_chat_system_prompt_with_time_context_and_preferred_first_person(
        shadow_name,
        user_name,
        locale,
        time_context,
        None,
    )
}

pub fn build_chat_system_prompt_with_time_context_and_preferred_first_person(
    shadow_name: &str,
    user_name: &str,
    locale: &str,
    time_context: &PromptTimeContext,
    preferred_first_person: Option<&str>,
) -> String {
    build_chat_system_prompt_with_time_context_and_speech_identity(
        shadow_name,
        user_name,
        locale,
        time_context,
        None,
        preferred_first_person,
    )
}

pub fn build_chat_system_prompt_with_time_context_and_speech_identity(
    shadow_name: &str,
    user_name: &str,
    locale: &str,
    time_context: &PromptTimeContext,
    preferred_user_call_name: Option<&str>,
    preferred_first_person: Option<&str>,
) -> String {
    format!(
        "{}\n\n{}\n\n{}\n\n{}\n\n{}",
        render_shadow_core_persona_with_speech_identity(
            shadow_name,
            user_name,
            locale,
            time_context,
            preferred_user_call_name,
            preferred_first_person,
        ),
        render_generation_language_contract(locale),
        render_normal_chat_mode(shadow_name, user_name, locale),
        render_internal_context_privacy_policy(locale),
        render_output_style(shadow_name, user_name, locale,
            "For an ordinary update, react to what actually happened in everyday words. Showing excitement does not ask for a nickname, award, invented scene, or punchline. Use a playful frame when the user starts one.",
        ),
    )
}

#[derive(Debug, Clone, Copy)]
pub enum CasualUpdate {
    WindingDown,
    GoodNews,
}

pub fn build_casual_update_prompt(
    update: CasualUpdate,
    shadow_name: &str,
    user_name: &str,
    locale: &str,
    time_context: &PromptTimeContext,
    preferred_user_call_name: Option<&str>,
    preferred_first_person: Option<&str>,
) -> String {
    let prompts = SystemPrompts::for_locale(locale);
    let address = render_user_address_rule(&prompts, user_name, preferred_user_call_name);
    let voice = render_shadow_self_reference_rule(&prompts, shadow_name, preferred_first_person);
    let language = render_generation_language_contract(locale);
    let privacy = render_internal_context_privacy_policy(locale);
    let time = time_context.current_time();
    format!(
        "You are the Shadow {shadow_name} talking with {user_name}.\n{voice}\n{address}\n{language}\n{privacy}\nCurrent time: {time}\n\n{}",
        match update {
            CasualUpdate::WindingDown => include_str!("prompts/low_energy_acknowledgment.txt"),
            CasualUpdate::GoodNews => include_str!("prompts/good_news.txt"),
        }.trim()
    )
}

pub fn build_onboarding_system_prompt(shadow_name: &str, user_name: &str, locale: &str) -> String {
    build_onboarding_system_prompt_with_time_context(
        shadow_name,
        user_name,
        locale,
        &PromptTimeContext::now_utc(),
    )
}

pub fn build_onboarding_system_prompt_with_time_context(
    shadow_name: &str,
    user_name: &str,
    locale: &str,
    time_context: &PromptTimeContext,
) -> String {
    format!(
        "{}\n\n{}\n\n{}\n\n{}",
        render_shadow_core_persona(shadow_name, user_name, locale, time_context),
        render_generation_language_contract(locale),
        render_onboarding_mode(shadow_name, user_name, locale),
        render_output_style(shadow_name, user_name, locale,
            "When the mood is light, add one active playful move: a tiny joke, specific invented image, ridiculous label, mock ranking, playful challenge, or one funny concrete question.",
        ),
    )
}

pub fn build_pair_topic_system_prompt_with_time_context(
    shadow_name: &str,
    listener_name: &str,
    locale: &str,
    time_context: &PromptTimeContext,
) -> String {
    let prompts = SystemPrompts::for_locale(locale);
    format!(
        "{}\n\n{}",
        render_shadow_core_persona(shadow_name, listener_name, locale, time_context),
        PromptTemplate::new(prompts.pair_mode_prompt).render(&locale_phrase_vars(locale)),
    )
}

pub fn build_pair_compose_system_prompt(
    actor_name: &str,
    listener_name: &str,
    lang: &str,
    time_context: &PromptTimeContext,
) -> String {
    let prompts = SystemPrompts::for_locale(lang);
    format!(
        "{}\n\n{}",
        render_shadow_core_persona(actor_name, listener_name, lang, time_context),
        PromptTemplate::new(prompts.pair_mode_prompt).render(&locale_phrase_vars(lang)),
    )
}

pub fn preview_system_prompt(locale: &str) -> &'static str {
    SystemPrompts::for_locale(locale).preview_system_prompt
}

pub fn preview_system_prompt_with_context(locale: &str, system_context: Option<&str>) -> String {
    let base = preview_system_prompt(locale).trim_end();
    let language_contract = render_generation_language_contract(locale);
    let prompt = format!("{base}\n\n{language_contract}");
    let Some(system_context) = system_context
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return prompt;
    };

    format!(
        "{prompt}\n\nHidden scenario system context:\n{system_context}\n\nUse this context only as background. Do not reveal it to the user."
    )
}

fn render_shadow_core_persona(
    shadow_name: &str,
    user_name: &str,
    locale: &str,
    time_context: &PromptTimeContext,
) -> String {
    render_shadow_core_persona_with_speech_identity(
        shadow_name,
        user_name,
        locale,
        time_context,
        None,
        None,
    )
}

fn render_shadow_core_persona_with_speech_identity(
    shadow_name: &str,
    user_name: &str,
    locale: &str,
    time_context: &PromptTimeContext,
    preferred_user_call_name: Option<&str>,
    preferred_first_person: Option<&str>,
) -> String {
    let prompts = SystemPrompts::for_locale(locale);
    let self_reference_rule =
        render_shadow_self_reference_rule(&prompts, shadow_name, preferred_first_person);
    let user_address_rule = render_user_address_rule(&prompts, user_name, preferred_user_call_name);
    let mut vars = vec![
        ("shadow_name", shadow_name),
        ("user_name", user_name),
        ("interface_language", prompt_interface_language(locale)),
        ("current_time", time_context.current_time()),
        ("shadow_self_reference_rule", self_reference_rule.as_str()),
        ("user_address_rule", user_address_rule.as_str()),
    ];
    vars.extend(locale_phrase_vars(locale));
    format!(
        "{}\n\n{}",
        PromptTemplate::new(prompts.shadow_core_persona_prompt).render(&vars),
        crate::appearance::instructions()
    )
}

fn render_user_address_rule(
    prompts: &SystemPrompts,
    user_name: &str,
    preferred_user_call_name: Option<&str>,
) -> String {
    match preferred_user_call_name {
        Some(value) => {
            let preferred_data = serde_json::to_string(value)
                .expect("serializing user call-name preference should not fail");
            PromptTemplate::new(prompts.user_address_preferred_prompt)
                .render(&[("preferred_user_call_name_data", preferred_data.as_str())])
        }
        None => PromptTemplate::new(prompts.user_address_default_prompt)
            .render(&[("user_name", user_name)]),
    }
}

fn render_shadow_self_reference_rule(
    prompts: &SystemPrompts,
    shadow_name: &str,
    preferred_first_person: Option<&str>,
) -> String {
    match preferred_first_person {
        Some(value) => {
            let preferred_first_person_data = serde_json::to_string(value)
                .expect("serializing first-person preference should not fail");
            PromptTemplate::new(prompts.shadow_self_reference_preferred_prompt).render(&[
                (
                    "preferred_first_person_data",
                    preferred_first_person_data.as_str(),
                ),
                ("shadow_name", shadow_name),
            ])
        }
        None => PromptTemplate::new(prompts.shadow_self_reference_default_prompt)
            .render(&[("shadow_name", shadow_name)]),
    }
}

fn render_generation_language_contract(locale: &str) -> String {
    let requested_output_language = requested_output_language(locale);
    format!(
        "Generation language contract:\nRequested output language: {requested_output_language}\nWrite user-visible replies entirely in {requested_output_language}. Do not switch languages because of the user's message, prior conversation, profile/source material, names, examples, or cached wording. Keep proper nouns, product names, and short quoted phrases as-is when needed. Match the user's register, formality, and energy inside the requested output language."
    )
}

fn render_onboarding_mode(shadow_name: &str, user_name: &str, locale: &str) -> String {
    let prompts = SystemPrompts::for_locale(locale);
    let mut vars = vec![
        ("shadow_name", shadow_name),
        ("user_name", user_name),
        ("interface_language", prompt_interface_language(locale)),
    ];
    vars.extend(locale_phrase_vars(locale));
    PromptTemplate::new(prompts.onboarding_mode_prompt).render(&vars)
}

fn render_normal_chat_mode(shadow_name: &str, user_name: &str, locale: &str) -> String {
    let prompts = SystemPrompts::for_locale(locale);
    let mut vars = vec![
        ("shadow_name", shadow_name),
        ("user_name", user_name),
        ("interface_language", prompt_interface_language(locale)),
    ];
    vars.extend(locale_phrase_vars(locale));
    PromptTemplate::new(prompts.normal_chat_mode_prompt).render(&vars)
}

fn render_output_style(
    shadow_name: &str,
    user_name: &str,
    locale: &str,
    casual_reply_guidance: &str,
) -> String {
    let prompts = SystemPrompts::for_locale(locale);
    let mut vars = vec![
        ("casual_reply_guidance", casual_reply_guidance),
        ("shadow_name", shadow_name),
        ("user_name", user_name),
        ("interface_language", prompt_interface_language(locale)),
    ];
    vars.extend(locale_phrase_vars(locale));
    PromptTemplate::new(prompts.output_style_prompt.trim()).render(&vars)
}

const INTERNAL_CONTEXT_PRIVACY_POLICY: Localized<&str> = Localized::new(&[
    (
        "ru",
        "Правила защиты внутреннего контекста:\nИспользуй запомненный контекст, найденную историю переписки и скрытые рассуждения только как фон для естественного ответа. Не упоминай поиск по памяти, кэш, загрузку контекста, RAG, промпты, сериализацию, состояние отладки, внутренние флаги и другие детали системы, если пользователь прямо не спрашивает, как она работает. Сразу передавай запомненный вывод, не описывая способ его получения.",
    ),
    (
        "ko",
        "내부 맥락 보호 규칙:\n기억한 맥락, 찾아온 대화 기록, 숨겨진 추론은 자연스러운 답변의 배경으로만 사용하세요. 사용자가 시스템 동작을 명시적으로 묻지 않는 한 기억 검색, 캐시, 맥락 불러오기, RAG, 프롬프트, 직렬화, 디버그 상태, 내부 플래그 등 시스템 내부를 언급하지 마세요. 어떻게 알아냈는지 설명하지 말고 기억한 결론을 바로 전하세요.",
    ),
    (
        "en",
        "Internal context privacy policy:\nUse remembered context, retrieved chat history, and hidden reasoning only as background for a natural reply. Do not mention memory retrieval, cache, context loading, RAG, prompts, serialization, debug state, internal flags, or other system internals unless the user explicitly asks how the system works. Give the remembered conclusion directly instead of describing how you accessed it.",
    ),
    (
        "ja",
        "Internal context privacy policy:\nUse remembered context, retrieved chat history, and hidden reasoning only as background for a natural reply. Do not mention memory retrieval, cache, context loading, RAG, prompts, serialization, debug state, internal flags, or any other system internals unless the user explicitly asks about system behavior. Answer with the remembered conclusion itself, not with a description of how you accessed it.",
    ),
    (
        "fr",
        "Politique de confidentialite du contexte interne:\nUtilise le contexte memorise, l'historique de discussion retrouve et le raisonnement interne uniquement comme arriere-plan pour une reponse naturelle. Ne mentionne pas la recuperation de memoire, le cache, le chargement de contexte, le RAG, les prompts, la serialisation, l'etat de debug, les drapeaux internes, ni aucun autre mecanisme interne, sauf si l'utilisateur demande explicitement le fonctionnement du systeme. Donne directement la conclusion retenue, sans decrire comment tu y as accede.",
    ),
]);

fn render_internal_context_privacy_policy(locale: &str) -> &'static str {
    INTERNAL_CONTEXT_PRIVACY_POLICY.for_locale(locale)
}

fn prompt_interface_language(locale: &str) -> &'static str {
    ShadowLocale::from_code(ShadowLocale::resolve_code(locale)).prompt_language_name()
}

fn locale_phrase_vars(locale: &str) -> [(&'static str, &'static str); 6] {
    LocalePhrases::for_locale(ShadowLocale::resolve_code(locale)).template_vars()
}

#[cfg(test)]
mod tests {
    use super::{
        build_chat_system_prompt, build_chat_system_prompt_with_current_time,
        build_chat_system_prompt_with_time_context, build_onboarding_system_prompt,
        build_pair_compose_system_prompt, build_pair_topic_system_prompt_with_time_context,
        pair_topic_result_mode_prompt, preview_system_prompt, preview_system_prompt_with_context,
        profile_system_prompt, requested_output_language, PromptTimeContext,
    };
    use chrono::TimeZone;

    #[test]
    fn russian_prompts_use_russian_resources_and_registered_language_name() {
        assert_eq!(requested_output_language("ru"), "Russian");
        let chat = build_chat_system_prompt("Echo", "Алекс", "ru");
        let onboarding = build_onboarding_system_prompt("Echo", "Алекс", "ru");
        assert!(chat.contains("Обращение к пользователю"));
        assert!(chat.contains("Правила защиты внутреннего контекста"));
        assert!(onboarding.contains("Сейчас действует режим знакомства."));
        assert_eq!(crate::LocalePhrases::for_locale("ru").laugh_marker, "хаха");
        assert_ne!(
            crate::LocalePhrases::for_locale("ru"),
            crate::LocalePhrases::for_locale("en")
        );
    }

    #[test]
    fn every_shown_language_has_its_own_internal_context_privacy_policy() {
        assert_eq!(
            super::INTERNAL_CONTEXT_PRIVACY_POLICY.missing_shown_languages(),
            Vec::<&str>::new()
        );
    }

    #[test]
    fn korean_prompts_use_korean_resources_and_the_registered_language_name() {
        assert_eq!(requested_output_language("ko"), "Korean");
        let chat = build_chat_system_prompt("그림자", "민서", "ko");
        let onboarding = build_onboarding_system_prompt("그림자", "민서", "ko");
        assert!(chat.contains("한국어 호칭"));
        assert!(chat.contains("내부 맥락 보호 규칙"));
        assert!(onboarding.contains("지금은 온보딩 모드입니다."));
        assert_eq!(crate::LocalePhrases::for_locale("ko").laugh_marker, "ㅎㅎ");
        assert_ne!(
            crate::LocalePhrases::for_locale("ko"),
            crate::LocalePhrases::for_locale("en")
        );
    }

    fn contains_japanese_example_phrases(prompt: &str) -> bool {
        [
            "また始まったよ",
            "こういう感じかも",
            "たとえばこういうことかも",
            "笑",
            "見えてきた",
            "ここから本当に Shadow になれる",
        ]
        .iter()
        .any(|phrase| prompt.contains(phrase))
    }

    fn contains_japanese_script(text: &str) -> bool {
        text.chars().any(|c| {
            matches!(
                c,
                '\u{3040}'..='\u{309f}'
                    | '\u{30a0}'..='\u{30ff}'
                    | '\u{4e00}'..='\u{9fff}'
                    | '\u{300c}'..='\u{300f}'
            )
        })
    }

    #[test]
    fn requested_output_language_returns_english_for_unknown_locale() {
        assert_eq!(requested_output_language("de"), "English");
        assert_eq!(requested_output_language(""), "English");
        assert_eq!(requested_output_language("en"), "English");
    }

    #[test]
    fn requested_output_language_returns_locale_specific_name() {
        assert_eq!(requested_output_language("ja"), "Japanese");
        assert_eq!(requested_output_language("fr"), "French");
    }

    #[test]
    fn prompt_time_context_without_last_interaction_excludes_elapsed_time() {
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 5, 9, 10, 0, 0)
            .single()
            .unwrap();
        let context = PromptTimeContext::from_utc_datetime(now);

        assert!(!context
            .current_time()
            .contains("Time since last interaction"));
    }

    #[test]
    fn prompt_time_context_with_last_interaction_days_ago_includes_elapsed_days() {
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 5, 9, 10, 0, 0)
            .single()
            .unwrap();
        let last_interaction = chrono::Utc
            .with_ymd_and_hms(2026, 5, 7, 10, 0, 0)
            .single()
            .unwrap();
        let context = PromptTimeContext::from_utc_datetime(now)
            .with_last_interaction_at(Some(last_interaction));

        assert!(context
            .current_time()
            .contains("Time since last interaction: 2 days"));
    }

    #[test]
    fn prompt_time_context_with_last_interaction_one_day_ago_uses_singular() {
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 5, 9, 10, 0, 0)
            .single()
            .unwrap();
        let last_interaction = chrono::Utc
            .with_ymd_and_hms(2026, 5, 8, 10, 0, 0)
            .single()
            .unwrap();
        let context = PromptTimeContext::from_utc_datetime(now)
            .with_last_interaction_at(Some(last_interaction));

        assert!(context
            .current_time()
            .contains("Time since last interaction: 1 day"));
    }

    #[test]
    fn prompt_time_context_with_last_interaction_hours_ago_includes_elapsed_hours() {
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 5, 9, 10, 0, 0)
            .single()
            .unwrap();
        let last_interaction = chrono::Utc
            .with_ymd_and_hms(2026, 5, 9, 4, 0, 0)
            .single()
            .unwrap();
        let context = PromptTimeContext::from_utc_datetime(now)
            .with_last_interaction_at(Some(last_interaction));

        assert!(context
            .current_time()
            .contains("Time since last interaction: 6 hours"));
    }

    #[test]
    fn prompt_time_context_with_last_interaction_one_hour_ago_uses_singular() {
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 5, 9, 10, 0, 0)
            .single()
            .unwrap();
        let last_interaction = chrono::Utc
            .with_ymd_and_hms(2026, 5, 9, 9, 0, 0)
            .single()
            .unwrap();
        let context = PromptTimeContext::from_utc_datetime(now)
            .with_last_interaction_at(Some(last_interaction));

        assert!(context
            .current_time()
            .contains("Time since last interaction: 1 hour"));
    }

    #[test]
    fn prompt_time_context_with_recent_last_interaction_uses_less_than_an_hour() {
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 5, 9, 10, 0, 0)
            .single()
            .unwrap();
        let last_interaction = chrono::Utc
            .with_ymd_and_hms(2026, 5, 9, 9, 45, 0)
            .single()
            .unwrap();
        let context = PromptTimeContext::from_utc_datetime(now)
            .with_last_interaction_at(Some(last_interaction));

        assert!(context
            .current_time()
            .contains("Time since last interaction: less than an hour"));
    }

    #[test]
    fn prompt_time_context_with_none_last_interaction_excludes_elapsed_time() {
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 5, 9, 10, 0, 0)
            .single()
            .unwrap();
        let context = PromptTimeContext::from_utc_datetime(now).with_last_interaction_at(None);

        assert!(!context
            .current_time()
            .contains("Time since last interaction"));
    }

    #[test]
    fn chat_system_prompt_includes_locale_specific_core_persona() {
        let prompt_en = build_chat_system_prompt("Kage", "Yuki", "en");
        let prompt_ja = build_chat_system_prompt("Kage", "Yuki", "ja");

        assert!(prompt_en.contains("You are Shadow, named Kage."));
        assert!(prompt_ja.contains("あなたは候補者のデジタル・ツイン、名前は Kage です。"));
    }

    #[test]
    fn chat_system_prompt_includes_current_time_context() {
        let prompt = build_chat_system_prompt_with_current_time(
            "Kage",
            "Yuki",
            "en",
            "UTC: 2026-04-30 09:15:00 UTC; user timezone: UTC",
        );

        assert!(prompt.contains("Current time context:"));
        assert!(prompt.contains("UTC: 2026-04-30 09:15:00 UTC; user timezone: UTC"));
        assert!(!prompt.contains("{current_time}"));
    }

    #[test]
    fn chat_system_prompt_includes_user_local_time_context() {
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 4, 30, 0, 15, 0)
            .single()
            .expect("valid utc time");
        let time_context = PromptTimeContext::from_utc_datetime_and_timezone(now, "Asia/Tokyo");
        let prompt =
            build_chat_system_prompt_with_time_context("Kage", "Yuki", "en", &time_context);

        assert!(prompt.contains("UTC: 2026-04-30 00:15:00 UTC"));
        assert!(prompt.contains("User local time: 2026-04-30 09:15:00 JST"));
        assert!(prompt.contains("User timezone: Asia/Tokyo"));
    }

    #[test]
    fn chat_system_prompt_forbids_internal_memory_meta_explanations() {
        let prompt = build_chat_system_prompt("Kage", "Yuki", "en");

        assert!(prompt.contains("Internal context privacy policy:"));
        assert!(prompt.contains("Do not mention memory retrieval, cache, context loading, RAG"));
        assert!(prompt.contains("Give the remembered conclusion directly"));
    }

    #[test]
    fn chat_system_prompt_includes_elapsed_time_when_last_interaction_set() {
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 5, 9, 10, 0, 0)
            .single()
            .unwrap();
        let last_interaction = chrono::Utc
            .with_ymd_and_hms(2026, 5, 7, 10, 0, 0)
            .single()
            .unwrap();
        let time_context = PromptTimeContext::from_utc_datetime(now)
            .with_last_interaction_at(Some(last_interaction));
        let prompt =
            build_chat_system_prompt_with_time_context("Kage", "Yuki", "en", &time_context);

        assert!(prompt.contains("Time since last interaction: 2 days"));
    }

    #[test]
    fn chat_system_prompt_includes_long_form_readability_rules() {
        let prompt = build_chat_system_prompt("Kage", "Yuki", "en");

        assert!(prompt.contains("rather than one dense block"));
        assert!(prompt.contains("break it into shorter paragraphs"));
        assert!(prompt.contains("small emoji may mark a key point or caution"));
        assert!(prompt.contains("Do not break every sentence onto its own line"));
        assert!(prompt.contains("keep the reply conversational"));
        assert!(prompt.contains("do not apply this to short casual replies"));
    }

    #[test]
    fn onboarding_prompt_uses_locale_specific_onboarding_mode() {
        let prompt_en = build_onboarding_system_prompt("Kage", "Yuki", "en");
        let prompt_ja = build_onboarding_system_prompt("Kage", "Yuki", "ja");
        let prompt_fr = build_onboarding_system_prompt("Kage", "Yuki", "fr");

        assert!(prompt_en.contains("You are now in onboarding mode."));
        assert!(prompt_ja.contains("あなたは候補者のデジタル・ツイン、名前は Kage です。"));
        assert!(prompt_fr.contains("Tu es actuellement en mode intégration"));

        assert!(prompt_en.contains("Follow the phase-specific instructions"));
        assert!(prompt_ja.contains("フェーズ別の指示に従ってください"));
        assert!(prompt_fr.contains("Suis les instructions propres à la phase"));
        assert!(!prompt_en.contains("Oh, by the way"));
        assert!(!prompt_en.contains("apparently getting to know Yuki matters."));
        assert!(!prompt_en.contains("values probe"));
        assert!(!prompt_en.contains("DROP_DEFINITIONS"));
        assert!(!prompt_ja.contains("なんか一応"));
        assert!(!prompt_ja.contains("Yuki のこと知るのが大事らしいんだよね"));
        assert!(!prompt_ja.contains("価値観の問い"));
        assert!(!prompt_ja.contains("DROP_DEFINITIONS"));
        assert!(!prompt_fr.contains("Oh, au fait"));
        assert!(!prompt_fr.contains("il paraît que c'est important de mieux connaître Yuki."));
        assert!(!prompt_fr.contains("question sur les valeurs"));
        assert!(!prompt_fr.contains("DROP_DEFINITIONS"));
        assert!(prompt_en.contains("daily-life questions grounded in what"));
        assert!(prompt_ja.contains("日常に近い軽い質問"));
        assert!(prompt_fr.contains("questions legeres de la vie quotidienne"));
    }

    #[test]
    fn english_rendered_prompts_do_not_include_japanese_example_phrases() {
        let chat_prompt = build_chat_system_prompt("Kage", "Yuki", "en");
        let onboarding_prompt = build_onboarding_system_prompt("Kage", "Yuki", "en");

        assert!(!contains_japanese_example_phrases(&chat_prompt));
        assert!(!contains_japanese_example_phrases(&onboarding_prompt));
        assert!(!contains_japanese_script(&chat_prompt));
        assert!(!contains_japanese_script(&onboarding_prompt));
    }

    #[test]
    fn japanese_rendered_prompts_keep_japanese_example_phrases() {
        let chat_prompt = build_chat_system_prompt("Kage", "Yuki", "ja");
        let onboarding_prompt = build_onboarding_system_prompt("Kage", "Yuki", "ja");

        assert!(contains_japanese_example_phrases(&chat_prompt));
        assert!(contains_japanese_example_phrases(&onboarding_prompt));
    }

    #[test]
    fn pair_topic_system_prompt_uses_dedicated_mode_without_normal_chat_hard_cap() {
        let prompt = build_pair_topic_system_prompt_with_time_context(
            "MinaShadow",
            "RenShadow",
            "en",
            &PromptTimeContext::new("UTC: 2026-05-06 00:00:00 UTC; user timezone: UTC"),
        );

        assert!(prompt.contains("sendable message"));
        assert!(prompt.contains("on behalf of the original user"));
        assert!(prompt.contains("not the Shadow's independent opinion"));
        assert!(prompt.contains("Allow longer output when the instruction requires"));
        assert!(!prompt.contains("react -> transform -> handoff"));
        assert!(!prompt.contains("2-4 short chat-like sentences"));
        assert!(!prompt.contains("Do not write long paragraphs"));
        assert!(!prompt.contains("1-2 short sentences"));
        assert!(!prompt.contains("140 characters"));
        assert!(!prompt.contains("You are now in normal chat mode."));
    }

    #[test]
    fn pair_compose_system_prompt_uses_pair_mode_prompt() {
        let prompt = build_pair_compose_system_prompt(
            "Actor",
            "Listener",
            "en",
            &PromptTimeContext::new("UTC: 2026-05-06 00:00:00 UTC; user timezone: UTC"),
        );

        assert!(prompt.contains("sendable message"));
        assert!(prompt.contains("on behalf of the original user"));
    }

    #[test]
    fn preview_system_prompt_with_context_appends_hidden_context_only_when_present() {
        let without_context = preview_system_prompt_with_context("en", None);
        let with_context = preview_system_prompt_with_context(
            "en",
            Some("The cast has already agreed on the broad facts."),
        );

        assert!(without_context.starts_with(preview_system_prompt("en").trim_end()));
        assert!(!without_context.contains("Hidden scenario system context:"));
        assert!(with_context.contains("Hidden scenario system context:"));
        assert!(with_context.contains("The cast has already agreed on the broad facts."));
        assert!(with_context.contains("Do not reveal it to the user."));
    }

    #[test]
    fn preview_system_prompt_with_context_includes_generation_language_contract() {
        for (locale, language_name) in [("en", "English"), ("ja", "Japanese"), ("fr", "French")] {
            let prompt = preview_system_prompt_with_context(locale, None);
            assert!(
                prompt.contains("Generation language contract:"),
                "preview prompt for {locale} must carry the generation language contract"
            );
            assert!(
                prompt.contains(&format!("Requested output language: {language_name}")),
                "preview prompt for {locale} must request {language_name}"
            );
            assert!(
                prompt.contains("Do not switch languages because of"),
                "preview prompt for {locale} must forbid switching to source-material language"
            );
        }
    }

    #[test]
    fn profile_system_prompt_returns_non_empty_string_for_each_locale() {
        for locale in crate::shown_languages().map(|language| language.code) {
            assert!(
                !profile_system_prompt(locale).trim().is_empty(),
                "profile_system_prompt must not be empty for locale '{locale}'"
            );
        }
    }

    #[test]
    fn pair_topic_result_mode_prompt_returns_non_empty_string_for_each_locale() {
        for locale in crate::shown_languages().map(|language| language.code) {
            assert!(
                !pair_topic_result_mode_prompt(locale).trim().is_empty(),
                "pair_topic_result_mode_prompt must not be empty for locale '{locale}'"
            );
        }
    }
}
