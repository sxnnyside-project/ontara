//! Every being as one row, so an author can read the cast the way a spreadsheet shows it.

use std::collections::{BTreeMap, BTreeSet};

use ontara_core::{
    BeingProfile, Entity, EntityId, FamilyTie, Membership, ModelReader, PlaceContainment,
    PropertyContent, PropertyDefinition, PropertyDefinitionId, PropertyValue, PropertyValueOwner,
    Reader, TypeKey, entity_type_chain,
};
use ontara_storage::StorageError;
use serde::Serialize;

use crate::workspace::{CommandError, Workspace};

// Tauri hands commands owned, deserialized arguments and `State`, so they cannot be borrowed.
#[allow(clippy::needless_pass_by_value)]
pub mod commands;

/// A column. `key` is one of the fixed columns, which the interface words itself, or the id of a
/// property, which carries its own `label`.
#[derive(Debug, Serialize)]
pub struct TableColumn {
    pub key: String,
    pub label: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TableRow {
    pub id: EntityId,
    pub name: String,
    pub entity_type: TypeKey,
    /// One cell per column, in the same order; empty when nothing is recorded.
    pub cells: Vec<String>,
}

/// Mirrored by `src/features/table/api/table-api.ts`.
#[derive(Debug, Serialize)]
pub struct CharacterTable {
    pub columns: Vec<TableColumn>,
    pub rows: Vec<TableRow>,
}

const FIXED: [&str; 6] = [
    "species",
    "birthplace",
    "region",
    "occupation",
    "parents",
    "factions",
];

fn cell(
    content: &PropertyContent,
    definition: &PropertyDefinition,
    names: &BTreeMap<EntityId, &str>,
) -> String {
    match content {
        PropertyContent::Text(text) => text.clone(),
        PropertyContent::Integer(number) => number.to_string(),
        PropertyContent::Real(number) => number.to_string(),
        PropertyContent::Boolean(value) => if *value { "✓" } else { "✗" }.to_owned(),
        PropertyContent::Date(instant) => instant
            .label
            .clone()
            .or_else(|| instant.day.map(|day| day.to_string()))
            .unwrap_or_default(),
        PropertyContent::EntityReference(id) => {
            names.get(id).copied().unwrap_or_default().to_owned()
        }
        PropertyContent::Choice(key) => match &definition.data_type {
            ontara_core::PropertyDataType::Choice { options } => options
                .iter()
                .find(|option| option.key == *key)
                .map_or_else(|| key.to_string(), |option| option.label.clone()),
            _ => key.to_string(),
        },
    }
}

/// What the fixed columns are read from.
struct Related<'a> {
    profiles: BTreeMap<EntityId, BeingProfile>,
    regions: BTreeMap<EntityId, BTreeSet<&'a str>>,
    parents: BTreeMap<EntityId, BTreeSet<&'a str>>,
    factions: BTreeMap<EntityId, BTreeSet<&'a str>>,
}

impl<'a> Related<'a> {
    fn read(
        reader: &impl ModelReader<Error = StorageError>,
        names: &BTreeMap<EntityId, &'a str>,
    ) -> Result<Self, CommandError> {
        let group = |pairs: Vec<(EntityId, EntityId)>| {
            let mut found: BTreeMap<EntityId, BTreeSet<&'a str>> = BTreeMap::new();
            for (of, other) in pairs {
                if let Some(name) = names.get(&other) {
                    found.entry(of).or_default().insert(name);
                }
            }
            found
        };
        Ok(Self {
            profiles: Reader::<BeingProfile>::list(reader)?
                .into_iter()
                .map(|profile| (profile.entity, profile))
                .collect(),
            regions: group(
                Reader::<PlaceContainment>::list(reader)?
                    .into_iter()
                    .map(|inside| (inside.child, inside.parent))
                    .collect(),
            ),
            parents: group(
                Reader::<FamilyTie>::list(reader)?
                    .into_iter()
                    .map(|tie| (tie.child, tie.parent))
                    .collect(),
            ),
            factions: group(
                Reader::<Membership>::list(reader)?
                    .into_iter()
                    .map(|membership| (membership.member, membership.faction))
                    .collect(),
            ),
        })
    }

    /// The fixed columns of one being, in the order of `FIXED`.
    fn cells(&self, being: EntityId, names: &BTreeMap<EntityId, &str>) -> Vec<String> {
        let join = |set: Option<&BTreeSet<&str>>| {
            set.map(|found| found.iter().copied().collect::<Vec<_>>().join(", "))
                .unwrap_or_default()
        };
        let name_of = |id: Option<EntityId>| {
            id.and_then(|id| names.get(&id).copied())
                .unwrap_or_default()
                .to_owned()
        };
        let profile = self.profiles.get(&being);
        let birthplace = profile.and_then(|p| p.birthplace);
        vec![
            name_of(profile.and_then(|p| p.species)),
            name_of(birthplace),
            join(birthplace.and_then(|place| self.regions.get(&place))),
            profile
                .and_then(|p| p.occupation.clone())
                .unwrap_or_default(),
            join(self.parents.get(&being)),
            join(self.factions.get(&being)),
        ]
    }
}

fn read(reader: &impl ModelReader<Error = StorageError>) -> Result<CharacterTable, CommandError> {
    let entities = Reader::<Entity>::list(reader)?;
    let names: BTreeMap<EntityId, &str> = entities
        .iter()
        .map(|entity| (entity.id, entity.name.as_str()))
        .collect();

    let mut is_being: BTreeMap<TypeKey, bool> = BTreeMap::new();
    let mut beings = Vec::new();
    for entity in entities.iter().filter(|entity| !entity.archived) {
        let being = if let Some(known) = is_being.get(&entity.entity_type) {
            *known
        } else {
            let being = entity_type_chain(reader, &entity.entity_type)?
                .iter()
                .any(|kind| kind.key.as_str() == "being");
            is_being.insert(entity.entity_type.clone(), being);
            being
        };
        if being {
            beings.push(entity);
        }
    }
    beings.sort_by_key(|entity| entity.name.to_lowercase());

    let related = Related::read(reader, &names)?;

    let mut values: BTreeMap<(EntityId, PropertyDefinitionId), Vec<PropertyContent>> =
        BTreeMap::new();
    for value in Reader::<PropertyValue>::list(reader)? {
        if let PropertyValueOwner::Entity(owner) = value.owner {
            values
                .entry((owner, value.definition))
                .or_default()
                .push(value.content);
        }
    }
    // Only the properties some being has a value for become columns.
    let mut definitions = Reader::<PropertyDefinition>::list(reader)?;
    definitions.retain(|definition| {
        beings
            .iter()
            .any(|being| values.contains_key(&(being.id, definition.id)))
    });
    definitions.sort_by_key(|definition| (definition.sort_order, definition.label.to_lowercase()));

    let rows = beings
        .iter()
        .map(|being| {
            let mut cells = related.cells(being.id, &names);
            cells.extend(definitions.iter().map(|definition| {
                values
                    .get(&(being.id, definition.id))
                    .map(|contents| {
                        contents
                            .iter()
                            .map(|content| cell(content, definition, &names))
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default()
            }));
            TableRow {
                id: being.id,
                name: being.name.clone(),
                entity_type: being.entity_type.clone(),
                cells,
            }
        })
        .collect();

    let columns = FIXED
        .iter()
        .map(|key| TableColumn {
            key: (*key).to_owned(),
            label: None,
        })
        .chain(definitions.iter().map(|definition| TableColumn {
            key: definition.id.to_string(),
            label: Some(definition.label.clone()),
        }))
        .collect();
    Ok(CharacterTable { columns, rows })
}

pub fn characters(workspace: &Workspace) -> Result<CharacterTable, CommandError> {
    workspace.read(|project| read(&project.reader()))
}

#[cfg(test)]
#[allow(clippy::expect_used)] // Fixtures fail the test loudly.
mod tests {
    use ontara_core::{Timestamp, TypeKey};

    use super::*;

    #[test]
    fn each_being_is_a_row_with_its_parents_and_factions() {
        let (_directory, workspace) = crate::workspace::fixture::workspace_with_project();
        workspace
            .record("dossier.save", |project| {
                let now = Timestamp::now();
                let key = |raw: &str| TypeKey::new(raw).expect("a valid key");
                project.edit(|editor| {
                    let ayla = editor.add_entity(Entity::new(key("character"), "Ayla", now))?;
                    let bren = editor.add_entity(Entity::new(key("character"), "Bren", now))?;
                    let order = editor.add_entity(Entity::new(key("faction"), "Order", now))?;
                    editor.add_family_tie(FamilyTie::new(
                        bren.id,
                        ayla.id,
                        key("biological"),
                        now,
                    ))?;
                    editor.add_membership(Membership::new(order.id, ayla.id, now))
                })?;
                Ok(())
            })
            .expect("records");

        let table = characters(&workspace).expect("reads");

        let names: Vec<_> = table.rows.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(names, ["Ayla", "Bren"], "a faction is not a row");
        assert_eq!(table.rows[0].cells[4], "Bren");
        assert_eq!(table.rows[0].cells[5], "Order");
    }
}
