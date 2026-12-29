use std::path::PathBuf;

use ontara_core::ImportReport;
use tauri::State;

use super::{SheetChoice, SheetPreview};
use crate::workspace::{CommandError, Workspace};

#[tauri::command(async)]
pub fn preview_spreadsheet(path: PathBuf) -> Result<Vec<SheetPreview>, CommandError> {
    super::preview(&path)
}

#[tauri::command(async)]
pub fn import_characters(
    workspace: State<'_, Workspace>,
    path: PathBuf,
    sheets: Vec<SheetChoice>,
    update: bool,
) -> Result<ImportReport, CommandError> {
    super::run(&workspace, &path, sheets, update)
}
