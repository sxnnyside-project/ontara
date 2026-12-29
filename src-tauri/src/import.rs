//! Bringing characters in from a spreadsheet: read it, let the author say what each column is,
//! then add the rows.

use std::path::Path;

use ontara_core::{ImportReport, ImportSheet, ImportTarget, Timestamp, suggest_target};
use ontara_storage::{Sheet, read_spreadsheet};
use serde::{Deserialize, Serialize};

use crate::workspace::{CommandError, Workspace};

// Tauri hands commands owned, deserialized arguments and `State`, so they cannot be borrowed.
#[allow(clippy::needless_pass_by_value)]
pub mod commands;

/// Mirrored by `src/features/table/api/import-api.ts`.
#[derive(Debug, Serialize)]
pub struct ColumnPreview {
    pub header: String,
    pub target: ImportTarget,
    pub example: String,
}

#[derive(Debug, Serialize)]
pub struct SheetPreview {
    pub name: String,
    pub rows: usize,
    pub columns: Vec<ColumnPreview>,
}

#[derive(Debug, Deserialize)]
pub struct ColumnChoice {
    pub header: String,
    pub target: ImportTarget,
}

#[derive(Debug, Deserialize)]
pub struct SheetChoice {
    pub name: String,
    pub columns: Vec<ColumnChoice>,
}

fn preview_of(sheet: Sheet) -> SheetPreview {
    let columns = sheet
        .headers
        .iter()
        .map(|header| ColumnPreview {
            header: header.clone(),
            target: suggest_target(header),
            example: sheet
                .rows
                .iter()
                .find_map(|row| row.get(header))
                .cloned()
                .unwrap_or_default(),
        })
        .collect();
    SheetPreview {
        name: sheet.name,
        rows: sheet.rows.len(),
        columns,
    }
}

pub fn preview(path: &Path) -> Result<Vec<SheetPreview>, CommandError> {
    Ok(read_spreadsheet(path)?
        .into_iter()
        .map(preview_of)
        .collect())
}

/// Imports the chosen sheets as one edit, so one undo removes all of it.
pub fn run(
    workspace: &Workspace,
    path: &Path,
    choices: Vec<SheetChoice>,
    update: bool,
) -> Result<ImportReport, CommandError> {
    let mut found = read_spreadsheet(path)?;
    let sheets = choices
        .into_iter()
        .map(|choice| {
            let at = found
                .iter()
                .position(|sheet| sheet.name == choice.name)
                .ok_or_else(|| {
                    CommandError::new("not_found", "That sheet is no longer in the file.")
                })?;
            Ok(ImportSheet {
                columns: choice
                    .columns
                    .into_iter()
                    .map(|column| (column.header, column.target))
                    .collect(),
                rows: found.remove(at).rows,
            })
        })
        .collect::<Result<Vec<_>, CommandError>>()?;
    workspace.record("cast.import", |project| {
        let now = Timestamp::now();
        Ok(project.edit(|editor| editor.import_characters(&sheets, update, now))?)
    })
}

#[cfg(test)]
#[allow(clippy::expect_used)] // Fixtures fail the test loudly.
mod tests {
    use super::*;

    #[test]
    fn a_sheet_becomes_characters_with_family_factions_and_properties() {
        let (directory, workspace) = crate::workspace::fixture::workspace_with_project();
        let path = directory.path().join("cast.csv");
        std::fs::write(
            &path,
            "Nombre;Padre;Facción;Edad;Raza\nAyla;Bren;Orden;17;Demonio\nBren;X;;6.000;Demonio\n",
        )
        .expect("writes");
        let sheets = preview(&path).expect("reads");
        let choices = || {
            vec![SheetChoice {
                name: "cast".into(),
                columns: sheets[0]
                    .columns
                    .iter()
                    .map(|column| ColumnChoice {
                        header: column.header.clone(),
                        target: column.target,
                    })
                    .collect(),
            }]
        };

        let report = run(&workspace, &path, choices(), false).expect("imports");

        assert_eq!((report.created, report.skipped), (2, 0), "{report:?}");
        let table = crate::table::characters(&workspace).expect("reads");
        let ayla = &table.rows[0].cells;
        assert_eq!((ayla[0].as_str(), ayla[4].as_str()), ("Demonio", "Bren"));
        assert_eq!((ayla[5].as_str(), ayla[6].as_str()), ("Orden", "17"));
        let ayla_id = table.rows[0].id;
        let tree = crate::graph::family_tree(&workspace, ayla_id).expect("reads");
        let father = tree
            .members
            .iter()
            .find(|member| member.entity.name == "Bren");
        assert_eq!(
            father.and_then(|member| member.gender),
            Some(ontara_core::Gender::Male)
        );
        let again = run(&workspace, &path, choices(), false).expect("imports");
        assert_eq!((again.created, again.skipped), (0, 2));
        let same = run(&workspace, &path, choices(), true).expect("imports");
        assert_eq!((same.updated, same.skipped), (0, 0), "{same:?}");

        // A changed cell is written; an emptied one keeps what was there.
        std::fs::write(
            &path,
            "Nombre;Padre;Facción;Edad;Raza\nAyla;Bren;;18;\nBren;X;;6.000;Demonio\n",
        )
        .expect("writes");
        let newer = run(&workspace, &path, choices(), true).expect("imports");
        assert_eq!((newer.created, newer.updated), (0, 1), "{newer:?}");
        let table = crate::table::characters(&workspace).expect("reads");
        let ayla = &table.rows[0].cells;
        assert_eq!((ayla[0].as_str(), ayla[6].as_str()), ("Demonio", "18"));
        crate::history::undo(&workspace).expect("undoes the update");

        crate::history::undo(&workspace).expect("undoes");
        let table = crate::table::characters(&workspace).expect("reads");
        assert!(table.rows.is_empty(), "one undo removes the whole import");
    }
}
