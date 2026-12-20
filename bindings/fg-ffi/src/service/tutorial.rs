use super::helpers::*;
use super::*;

impl Service {
    /// Returns the localized beginner guide plus its completion state.
    ///
    /// The UI passes the language it actually resolved from `system`, so the
    /// guide follows the same locale as the surrounding Compose resources. A
    /// call without a language uses the preference stored in `launcher.toml`.
    pub(super) fn tutorial_get(&self, params: &Value) -> Result<Value> {
        let language = match params.get("language") {
            Some(value) => fg_core::LanguagePreference::from_value(&as_string(value)),
            None => self.config()?.appearance.language,
        };
        let completed = fg_core::tutorial::completed(&self.root);
        to_value(fg_core::tutorial::guide(language, completed))
    }

    /// Persists that the user finished or dismissed the beginner guide.
    pub(super) fn tutorial_complete(&self) -> Result<Value> {
        fg_core::tutorial::mark_completed(&self.root)?;
        Ok(json!({ "completed": true }))
    }
}
