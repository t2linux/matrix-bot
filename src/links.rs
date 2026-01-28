use std::{collections::HashMap, path::Path};
use anyhow::Result;
use tokio::fs;

#[derive(Clone, Debug)]
pub struct LinkStore {
    links: HashMap<String, String>,
}

impl LinkStore {
    pub async fn new(path: impl AsRef<Path>) -> Result<Self> {
        let content = fs::read_to_string(path).await?;
        let links: HashMap<String, String> = serde_json::from_str(&content)?;
        Ok(Self { links })
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.links.get(key)
    }

    pub fn list_keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.links.keys().cloned().collect();
        keys.sort();
        keys
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn test_load_and_get() -> Result<()> {
        let mut file = NamedTempFile::new()?;
        writeln!(file, r#"{{ "foo": "bar" }}"#)?;
        
        let store = LinkStore::new(file.path()).await?;
        assert_eq!(store.get("foo"), Some(&"bar".to_string()));
        assert_eq!(store.get("baz"), None);
        Ok(())
    }
}
