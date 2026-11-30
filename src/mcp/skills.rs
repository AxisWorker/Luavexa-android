//! Bundled agent guidance, read through the normal MCP Read permission gate.
use serde_json::{json, Value as J};

const NAME: &str = "luavexa-mcp";
const OVERVIEW: &str = include_str!("../../skills/luavexa-mcp/SKILL.md");

const REFERENCES: &[(&str, &str, &str)] = &[
    ("tools", "Tool arguments, contexts, files and collaboration", include_str!("../../skills/luavexa-mcp/references/tools.md")),
    ("building", "Maps, scene structure, spawn and traversal", include_str!("../../skills/luavexa-mcp/references/building.md")),
    ("coding", "Luau architecture, security and lifecycle", include_str!("../../skills/luavexa-mcp/references/coding.md")),
    ("ui", "Game GUI, input, animation and presentation", include_str!("../../skills/luavexa-mcp/references/ui.md")),
    ("testing", "Reproduction, Play tests and verification", include_str!("../../skills/luavexa-mcp/references/testing.md")),
    ("compatibility", "Luavexa runtime and MCP boundaries", include_str!("../../skills/luavexa-mcp/references/compatibility.md")),
    ("sources", "Reference sources and attribution", include_str!("../../skills/luavexa-mcp/references/sources.md")),
    ("licenses", "Third-party reference license notices", include_str!("../../skills/luavexa-mcp/THIRD-PARTY-NOTICES.md")),
];

pub(super) fn list() -> J {
    json!({ "skills": [{
        "name": NAME,
        "description": "Develop and debug place projects through Luavexa MCP, with focused guides loaded as needed.",
        "entrypoint": "overview",
        "references": REFERENCES.iter().map(|(id, title, _)| json!({ "reference": id, "description": title })).collect::<Vec<_>>()
    }] })
}

pub(super) fn read(args: &J) -> Result<&'static str, String> {
    match args.get("name").and_then(J::as_str) {
        Some(NAME) => {}
        Some(_) => return Err("Unknown skill. Use list_skills for available names.".into()),
        None => return Err("name must be a skill name from list_skills.".into()),
    }
    let reference = match args.get("reference") {
        None => "overview",
        Some(J::String(value)) => value.as_str(),
        Some(_) => return Err("reference must be a string from the skill catalog.".into()),
    };
    if reference == "overview" {
        return Ok(OVERVIEW);
    }
    REFERENCES.iter().find(|(id, _, _)| *id == reference).map(|(_, _, text)| *text)
        .ok_or_else(|| "Unknown reference. Use list_skills for available references.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_references_are_readable_and_bounded() {
        let catalog = list();
        let skill = &catalog["skills"][0];
        assert_eq!(read(&json!({ "name": skill["name"] })).unwrap(), OVERVIEW);
        for item in skill["references"].as_array().unwrap() {
            let body = read(&json!({ "name": NAME, "reference": item["reference"] })).unwrap();
            assert!(!body.trim().is_empty());
            assert!(body.len() < 16_384);
        }
        let schema = super::super::tools::list().into_iter().find(|tool| tool["name"] == "get_skill").unwrap();
        let advertised = schema["inputSchema"]["properties"]["reference"]["enum"].as_array().unwrap();
        assert_eq!(advertised.len(), REFERENCES.len() + 1);
        for reference in advertised {
            assert!(read(&json!({ "name": NAME, "reference": reference })).is_ok());
        }
    }

    #[test]
    fn invalid_names_types_and_paths_do_not_read_files() {
        for args in [
            json!({}), json!({ "name": false }), json!({ "name": "other" }),
            json!({ "name": NAME, "reference": null }),
            json!({ "name": NAME, "reference": "../../mcp.json" }),
            json!({ "name": NAME, "reference": "C:\\secrets.txt" }),
        ] {
            assert!(read(&args).is_err());
        }
    }
}
