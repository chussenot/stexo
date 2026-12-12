//! Validation of a loaded factory definition, before any resolution.

use anyhow::{anyhow, Result};

use super::loader::FactoryDefinition;

/// schemaVersion values accepted today. The open spec requires "0.1"; Warp's
/// product and its published examples still write "v1alpha1", so both are
/// accepted and the value is carried into the plan so the difference stays
/// visible instead of being silently normalised away.
pub const ACCEPTED_SCHEMA_VERSIONS: [&str; 2] = ["0.1", "v1alpha1"];

pub fn validate_factory(def: &FactoryDefinition) -> Result<()> {
    let v = &def.factory.schema_version;
    if !ACCEPTED_SCHEMA_VERSIONS.contains(&v.as_str()) {
        return Err(anyhow!(
            "factory.yaml: unsupported schemaVersion {v:?} (accepted: 0.1, v1alpha1)"
        ));
    }
    if def.factory.name.trim().is_empty() {
        return Err(anyhow!("factory.yaml: name must not be empty"));
    }
    if let Some(bp) = &def.factory.blueprint {
        if bp.stages.is_empty() {
            return Err(anyhow!("factory.yaml: blueprint declares no stages"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::loader::FactoryYaml;
    use std::path::PathBuf;

    fn def(yaml: &str) -> FactoryDefinition {
        let factory: FactoryYaml = serde_yaml::from_str(yaml).unwrap();
        FactoryDefinition {
            root: PathBuf::from("."),
            factory,
        }
    }

    #[test]
    fn rejects_unknown_schema_version() {
        assert!(validate_factory(&def("schemaVersion: \"9.9\"\nname: x\n")).is_err());
    }

    #[test]
    fn rejects_empty_name() {
        assert!(validate_factory(&def("schemaVersion: \"0.1\"\nname: \"\"\n")).is_err());
    }

    #[test]
    fn accepts_both_known_versions() {
        assert!(validate_factory(&def("schemaVersion: \"0.1\"\nname: x\n")).is_ok());
        assert!(validate_factory(&def("schemaVersion: v1alpha1\nname: x\n")).is_ok());
    }
}
