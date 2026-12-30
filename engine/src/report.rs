//! Optional second check against the original project snapshot.
use super::*;
pub(super) fn process(project: Option<&str>, file: Option<&str>) -> Result<V> {
    let template = project
        .map(|path| checklist::template(&scan::project(Path::new(path))?))
        .transpose()?;
    if let Some(file) = file {
        let report = read(Path::new(file))?;
        if template.is_some_and(|t| t["scan"] != report["scan"]) {
            return Err("project no longer matches the original scan".into());
        }
        checklist::validate(&report)
    } else {
        template.ok_or_else(|| "--checklist requires --project".into())
    }
}
