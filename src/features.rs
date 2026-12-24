pub fn append_feature_guidance(prompt: &mut String) {
    let specs = [
        include_str!("specs/features/normal_chat.md"),
        include_str!("specs/features/playground.md"),
        include_str!("specs/features/reflection_talk.md"),
        include_str!("specs/features/group_chat.md"),
        include_str!("specs/features/shadow_chat.md"),
    ];
    prompt.push_str("\n\n");
    prompt.push_str(
        &include_str!("prompts/features.txt").replace("{feature_specs}", &specs.join("\n")),
    );
}
