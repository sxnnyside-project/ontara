use tauri::State;

use super::CharacterTable;
use crate::workspace::{CommandError, Workspace};

#[tauri::command(async)]
pub fn get_character_table(
    workspace: State<'_, Workspace>,
) -> Result<CharacterTable, CommandError> {
    super::characters(&workspace)
}
