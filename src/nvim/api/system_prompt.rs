use agent_client_protocol::v1::schema::{
    ContentBlock, SystemPrompt, SystemPromptMode, TextContent,
};
use nvim_oxi::{
    Dictionary, Object, ObjectKind,
    conversion::{Error as ConversionError, FromObject},
    lua::{Error, Poppable, Pushable},
};

/// A client-provided system prompt (ACP `systemPrompt`).
///
/// `content` is always a list of text strings. We keep the interface uniform so
/// callers pass an array of strings rather than polymorphic content blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemPromptConfig {
    pub mode: SystemPromptMode,
    pub content: Vec<String>,
}

fn parse_mode(dict: &Dictionary) -> Result<SystemPromptMode, ConversionError> {
    match dict.get("mode") {
        None => Ok(SystemPromptMode::Append),
        Some(obj) => {
            let value: nvim_oxi::String = obj.clone().try_into().map_err(|_| {
                ConversionError::Other("system_prompt.mode must be a string".to_string())
            })?;
            match value.to_string().as_str() {
                "append" => Ok(SystemPromptMode::Append),
                "override" => Ok(SystemPromptMode::Override),
                other => Err(ConversionError::Other(format!(
                    "Invalid system_prompt.mode '{}': expected 'append' or 'override'",
                    other
                ))),
            }
        }
    }
}

fn parse_content(dict: &Dictionary) -> Result<Vec<String>, ConversionError> {
    let obj = dict.get("content").ok_or_else(|| {
        ConversionError::Other("Missing 'content' field in system_prompt".to_string())
    })?;

    if !matches!(obj.kind(), ObjectKind::Array) {
        return Err(ConversionError::Other(
            "system_prompt.content must be an array of strings".to_string(),
        ));
    }

    let array = unsafe { obj.clone().into_array_unchecked() };
    if array.is_empty() {
        return Err(ConversionError::Other(
            "system_prompt.content must not be empty".to_string(),
        ));
    }

    array
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            let text: nvim_oxi::String = item.try_into().map_err(|_| {
                ConversionError::Other(format!("system_prompt.content[{}] must be a string", index))
            })?;
            let text = text.to_string();
            if text.is_empty() {
                return Err(ConversionError::Other(format!(
                    "system_prompt.content[{}] must not be empty",
                    index
                )));
            }
            Ok(text)
        })
        .collect()
}

impl From<SystemPromptConfig> for SystemPrompt {
    fn from(config: SystemPromptConfig) -> Self {
        let content = config
            .content
            .into_iter()
            .map(|text| ContentBlock::Text(TextContent::new(text)))
            .collect();
        SystemPrompt::new(content).mode(config.mode)
    }
}

impl FromObject for SystemPromptConfig {
    fn from_object(obj: Object) -> Result<Self, ConversionError> {
        let dict: Dictionary = crate::nvim::configuration::dict_from_object(obj)?;
        let mode = parse_mode(&dict)?;
        let content = parse_content(&dict)?;
        Ok(Self { mode, content })
    }
}

impl Poppable for SystemPromptConfig {
    unsafe fn pop(lua_state: *mut nvim_oxi::lua::ffi::State) -> Result<Self, Error> {
        let obj = unsafe { Object::pop(lua_state)? };
        Self::from_object(obj).map_err(|e| Error::RuntimeError(e.to_string()))
    }
}

impl SystemPromptConfig {
    fn to_dictionary(self) -> Dictionary {
        let mut dict = Dictionary::new();
        dict.insert(
            "mode",
            match self.mode {
                SystemPromptMode::Override => "override",
                _ => "append",
            },
        );
        let content: nvim_oxi::Array = self.content.into_iter().collect();
        dict.insert("content", content);
        dict
    }
}

impl From<SystemPromptConfig> for Object {
    fn from(config: SystemPromptConfig) -> Self {
        Object::from(config.to_dictionary())
    }
}

impl Pushable for SystemPromptConfig {
    unsafe fn push(self, state: *mut nvim_oxi::lua::ffi::State) -> Result<i32, Error> {
        unsafe { Object::from(self.to_dictionary()).push(state) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvim_oxi::Array;
    use pretty_assertions::assert_eq;
    use proptest::prelude::*;

    fn content_array(values: &[&str]) -> Array {
        values.iter().map(|value| (*value).to_string()).collect()
    }

    fn system_prompt_dict(mode: Option<&str>, content: Array) -> Dictionary {
        let mut dict = Dictionary::new();
        if let Some(mode) = mode {
            dict.insert("mode", mode);
        }
        dict.insert("content", content);
        dict
    }

    #[test]
    fn parses_array_of_strings_with_default_append_mode() {
        let dict = system_prompt_dict(None, content_array(&["one", "two"]));
        let config = SystemPromptConfig::from_object(Object::from(dict)).unwrap();
        assert_eq!(
            config,
            SystemPromptConfig {
                mode: SystemPromptMode::Append,
                content: vec!["one".to_string(), "two".to_string()],
            }
        );
    }

    #[test]
    fn parses_override_mode() {
        let dict = system_prompt_dict(Some("override"), content_array(&["replace"]));
        let config = SystemPromptConfig::from_object(Object::from(dict)).unwrap();
        assert_eq!(config.mode, SystemPromptMode::Override);
    }

    #[test]
    fn rejects_missing_content() {
        let mut dict = Dictionary::new();
        dict.insert("mode", "append");
        let result = SystemPromptConfig::from_object(Object::from(dict));
        assert!(result.is_err());
    }

    #[test]
    fn rejects_empty_content_array() {
        let dict = system_prompt_dict(Some("append"), content_array(&[]));
        let result = SystemPromptConfig::from_object(Object::from(dict));
        assert!(result.is_err());
    }

    #[test]
    fn rejects_non_string_content_entry() {
        let mut dict = Dictionary::new();
        dict.insert("mode", "append");
        let content = Array::from_iter(vec![Object::from(42_i64)]);
        dict.insert("content", content);
        let result = SystemPromptConfig::from_object(Object::from(dict));
        assert!(result.is_err());
    }

    #[test]
    fn rejects_empty_string_content_entry() {
        let dict = system_prompt_dict(Some("append"), content_array(&[""]));
        let result = SystemPromptConfig::from_object(Object::from(dict));
        assert!(result.is_err());
    }

    #[test]
    fn rejects_unknown_mode() {
        let dict = system_prompt_dict(Some("replace"), content_array(&["hello"]));
        let result = SystemPromptConfig::from_object(Object::from(dict));
        assert!(result.is_err());
    }

    #[test]
    fn rejects_non_string_mode() {
        let mut dict = Dictionary::new();
        dict.insert("mode", 42_i64);
        dict.insert("content", content_array(&["hello"]));
        let result = SystemPromptConfig::from_object(Object::from(dict));
        assert!(result.is_err());
    }

    #[test]
    fn rejects_non_array_content() {
        let mut dict = Dictionary::new();
        dict.insert("mode", "append");
        dict.insert("content", "hello");
        let result = SystemPromptConfig::from_object(Object::from(dict));
        assert!(result.is_err());
    }

    #[test]
    fn converts_to_object_dictionary() {
        let config = SystemPromptConfig {
            mode: SystemPromptMode::Append,
            content: vec!["a".to_string()],
        };
        let obj = Object::from(config);
        let dict: Dictionary = crate::nvim::configuration::dict_from_object(obj).unwrap();
        let mode: nvim_oxi::String = dict.get("mode").unwrap().clone().try_into().unwrap();
        assert_eq!(mode.to_string(), "append".to_string());
    }

    #[test]
    fn converts_override_to_object_dictionary() {
        let config = SystemPromptConfig {
            mode: SystemPromptMode::Override,
            content: vec!["a".to_string(), "b".to_string()],
        };
        let obj = Object::from(config);
        let dict: Dictionary = crate::nvim::configuration::dict_from_object(obj).unwrap();
        let mode: nvim_oxi::String = dict.get("mode").unwrap().clone().try_into().unwrap();
        assert_eq!(mode.to_string(), "override".to_string());
    }

    #[test]
    fn from_object_rejects_non_dictionary() {
        let result = SystemPromptConfig::from_object(Object::from(42_i64));
        assert!(result.is_err());
    }

    #[test]
    fn converts_to_sdk_system_prompt() {
        let config = SystemPromptConfig {
            mode: SystemPromptMode::Override,
            content: vec!["a".to_string(), "b".to_string()],
        };
        let prompt = SystemPrompt::from(config);
        let expected = SystemPrompt::new(vec![
            ContentBlock::Text(TextContent::new("a".to_string())),
            ContentBlock::Text(TextContent::new("b".to_string())),
        ])
        .mode(SystemPromptMode::Override);
        assert_eq!(prompt, expected);
    }

    proptest! {
        #[test]
        fn parse_never_panics_on_arbitrary_mode_and_strings(
            mode in ".*",
            content in proptest::collection::vec(".*", 0..5)
        ) {
            let mut dict = Dictionary::new();
            dict.insert("mode", mode);
            let content: Array = content.into_iter().collect();
            dict.insert("content", content);
            let _ = SystemPromptConfig::from_object(Object::from(dict));
        }
    }
}
