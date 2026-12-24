#[derive(serde::Serialize)]
pub struct Appearance<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evolved: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shape: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<&'a [&'a str]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accessories: Option<&'a [&'a str]>,
}

pub(crate) fn instructions() -> String {
    include_str!("prompts/appearance.txt").replace(
        "{appearance_spec}",
        include_str!("specs/appearance.md").trim(),
    )
}

pub fn append_appearance(prompt: &mut String, appearance: &Appearance<'_>) {
    prompt.push_str("\n\nCurrent appearance facts for the speaker:\n");
    prompt.push_str(&serde_json::to_string(appearance).expect("serializable appearance"));
}
