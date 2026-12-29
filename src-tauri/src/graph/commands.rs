use ontara_core::{EntityId, GraphQuery};
use tauri::State;

use super::{FamilyTreeView, GraphView};
use crate::workspace::{CommandError, Workspace};

#[tauri::command(async)]
pub fn explore_graph(
    workspace: State<'_, Workspace>,
    query: GraphQuery,
) -> Result<GraphView, CommandError> {
    super::neighborhood(&workspace, &query)
}

#[tauri::command(async)]
pub fn get_family_tree(
    workspace: State<'_, Workspace>,
    entity: EntityId,
) -> Result<FamilyTreeView, CommandError> {
    super::family_tree(&workspace, entity)
}
