//! Bringing a cast in from the columns of a spreadsheet.
//!
//! Each row becomes a character. A column says what its cells are; cells an author left unknown
//! are not recorded. A row whose name already exists is skipped, or, when the author asks,
//! updates that character. Updating writes what the sheet says and removes nothing: an empty
//! cell leaves the field as it is. Either way, importing the same sheet twice adds nothing.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{EditError, Failure, ModelEditor};
use crate::being::{BeingProfile, BeingTrait, FamilyTie};
use crate::entity::Entity;
use crate::error::DomainError;
use crate::faction::Membership;
use crate::identifier::{EntityId, PropertyDefinitionId};
use crate::place::PlaceContainment;
use crate::property_definition::{PropertyDataType, PropertyDefinition, PropertyOwner};
use crate::property_value::{PropertyContent, PropertyValue, PropertyValueOwner};
use crate::repository::ModelRepository;
use crate::timestamp::Timestamp;
use crate::type_key::TypeKey;

/// What the cells of one column are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportTarget {
    Ignore,
    Name,
    Summary,
    Description,
    Species,
    Gender,
    Occupation,
    Birthplace,
    /// The region the birthplace is in.
    Region,
    Parent,
    Faction,
    Ability,
    /// Said after the ability of the same row.
    AbilityDetail,
    Weakness,
    Tag,
    /// A property named after the column.
    Property,
}

/// The rows of one sheet, with what each of its columns is, in order.
#[derive(Debug, Clone)]
pub struct ImportSheet {
    pub columns: Vec<(String, ImportTarget)>,
    /// Each row maps headers to cells.
    pub rows: Vec<BTreeMap<String, String>>,
}

/// Something about a row the author should know.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImportNote {
    pub code: &'static str,
    pub name: String,
    pub detail: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ImportReport {
    pub created: usize,
    pub updated: usize,
    pub skipped: usize,
    pub notes: Vec<ImportNote>,
}

/// What a column is taken to be from its header, for the author to correct.
#[must_use]
pub fn suggest_target(header: &str) -> ImportTarget {
    use ImportTarget as T;
    let header = header.to_lowercase();
    let first = header
        .split(|c: char| !c.is_alphanumeric())
        .find(|word| !word.is_empty())
        .unwrap_or_default();
    match first {
        "nombre" | "name" => T::Name,
        "padre" | "madre" | "father" | "mother" | "parent" => T::Parent,
        "raza" | "especie" | "species" | "race" => T::Species,
        "género" | "genero" | "gender" => T::Gender,
        "ocupación" | "ocupacion" | "occupation" => T::Occupation,
        "ciudad" | "city" | "birthplace" => T::Birthplace,
        "región" | "region" => T::Region,
        "facción" | "faccion" | "faction" => T::Faction,
        "habilidades" | "habilidad" | "ability" | "abilities" => T::Ability,
        "efecto" => T::AbilityDetail,
        "limitación" | "limitacion" | "debilidad" | "weakness" => T::Weakness,
        "arquetipo" | "resumen" | "summary" => T::Summary,
        "descripción" | "descripcion" | "description" => T::Description,
        "n" | "no" | "fullart" | "" => T::Ignore,
        _ => T::Property,
    }
}

fn parent_gender(header: &str) -> Option<&'static str> {
    match header.trim().to_lowercase().as_str() {
        "padre" => Some("Masculino"),
        "madre" => Some("Femenino"),
        "father" => Some("Male"),
        "mother" => Some("Female"),
        _ => None,
    }
}

fn known(cell: &str) -> Option<&str> {
    let cell = cell.trim();
    let unknown = ["", "x", "n/a", "???", "-"];
    (!unknown.contains(&cell.to_lowercase().as_str())).then_some(cell)
}

fn property_key(header: &str) -> String {
    let mut key: String = header
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            c if c.is_ascii_alphanumeric() => c,
            _ => '_',
        })
        .collect();
    key.truncate(50);
    let key = key.trim_matches('_');
    if key.starts_with(|c: char| c.is_ascii_alphabetic()) {
        key.to_owned()
    } else {
        format!("column_{key}")
    }
}

/// One row of the sheet, read by what its columns are.
struct Row<'a> {
    columns: &'a [(String, ImportTarget)],
    cells: &'a BTreeMap<String, String>,
}

impl Row<'_> {
    fn get(&self, target: ImportTarget) -> Vec<String> {
        self.columns
            .iter()
            .filter(|(_, t)| *t == target)
            .filter_map(|(header, _)| known(self.cells.get(header)?).map(str::to_owned))
            .collect()
    }
}

/// A row with something to write: its character, the name, and whether it was there before.
type Pending<'a> = (EntityId, String, Row<'a>, bool);

/// Entities that can be referred to by name, one set per class of type.
type Known = BTreeMap<(&'static str, String), EntityId>;

/// What the characters already have, so that nothing is added twice.
#[derive(Default)]
struct Recorded {
    parents: BTreeSet<(EntityId, EntityId)>,
    memberships: BTreeSet<(EntityId, EntityId)>,
    traits: BTreeSet<(EntityId, String, String)>,
}

impl<R: ModelRepository> ModelEditor<'_, R> {
    /// Adds the characters in `sheets`, all of them before any tie, so that a parent may be on
    /// another sheet. With `update`, a row naming a character that was already there changes it.
    pub fn import_characters(
        &mut self,
        sheets: &[ImportSheet],
        update: bool,
        now: Timestamp,
    ) -> Result<ImportReport, Failure<R>> {
        let mut report = ImportReport::default();
        let mut names = self.known_entities()?;
        let mut recorded = self.recorded()?;
        let pending = self.add_characters(&mut names, sheets, update, &mut report, now)?;

        // Second pass: a parent may be further down than the child.
        let mut properties = BTreeMap::new();
        for sheet in sheets {
            properties.extend(self.import_properties(&sheet.columns, &sheet.rows)?);
        }
        let mut values: BTreeMap<_, _> = self
            .list::<PropertyValue>()?
            .into_iter()
            .filter_map(|value| match value.owner {
                PropertyValueOwner::Entity(owner) => Some(((owner, value.definition), value)),
                PropertyValueOwner::Relationship(_) => None,
            })
            .collect();
        let mut genders = BTreeMap::new();
        for (id, name, row, existing) in pending {
            let notes = &mut report.notes;
            let mut changed = existing && self.import_text(id, &row, now)?;
            changed |= self.import_profile(&mut names, id, &name, &row, notes, now)?;
            changed |= self.import_ties(
                &mut names,
                &mut recorded,
                id,
                &name,
                &row,
                existing,
                notes,
                now,
            )?;
            for (header, target) in row.columns {
                let parent = row.cells.get(header).and_then(|cell| known(cell));
                if let (ImportTarget::Parent, Some(parent), Some(gender)) =
                    (target, parent, parent_gender(header))
                {
                    genders.insert(names[&("being", parent.to_lowercase())], gender);
                }
            }
            changed |= self.import_traits(&mut recorded, id, &name, &row, notes, now)?;
            changed |= self.import_values(&mut values, &properties, id, &name, &row, notes, now)?;
            if existing && changed {
                report.updated += 1;
            }
        }
        // Last, so that no row's own profile overwrites it.
        for (parent, gender) in genders {
            let mut profile = self
                .find::<BeingProfile>(&parent)?
                .unwrap_or_else(|| BeingProfile::new(parent));
            if profile.gender.is_none() {
                profile.gender = Some(gender.to_owned());
                self.set_being_profile(profile)?;
            }
        }
        Ok(report)
    }

    /// Adds the characters that are new and says which rows still have something to write,
    /// each with whether its character was there before.
    fn add_characters<'a>(
        &mut self,
        names: &mut Known,
        sheets: &'a [ImportSheet],
        update: bool,
        report: &mut ImportReport,
        now: Timestamp,
    ) -> Result<Vec<Pending<'a>>, Failure<R>> {
        // Those that were there before, each updated by one row only.
        let mut there: BTreeSet<String> = names
            .keys()
            .filter(|(class, _)| *class == "being")
            .map(|(_, name)| name.clone())
            .collect();
        let mut pending = Vec::new();
        for sheet in sheets {
            for cells in &sheet.rows {
                let row = Row {
                    columns: &sheet.columns,
                    cells,
                };
                let Some(name) = row.get(ImportTarget::Name).into_iter().next() else {
                    continue;
                };
                let key = ("being", name.to_lowercase());
                if let Some(id) = names.get(&key).copied() {
                    if update && there.remove(&key.1) {
                        pending.push((id, name, row, true));
                    } else {
                        report.skipped += 1;
                        report.notes.push(ImportNote {
                            code: "already_exists",
                            name,
                            detail: String::new(),
                        });
                    }
                    continue;
                }
                let mut entity = Entity::new(TypeKey::from_static("character"), name.clone(), now);
                entity.summary = row.get(ImportTarget::Summary).join(" ");
                entity.description = row.get(ImportTarget::Description).join("\n\n");
                entity.tags = row.get(ImportTarget::Tag).into_iter().collect();
                let id = self.add_entity(entity)?.id;
                names.insert(key, id);
                report.created += 1;
                pending.push((id, name, row, false));
            }
        }
        Ok(pending)
    }

    #[allow(clippy::too_many_arguments)] // One row's context; a struct would only rename it.
    fn import_values(
        &mut self,
        values: &mut BTreeMap<(EntityId, PropertyDefinitionId), PropertyValue>,
        properties: &BTreeMap<String, PropertyDefinitionId>,
        id: EntityId,
        name: &str,
        row: &Row<'_>,
        notes: &mut Vec<ImportNote>,
        now: Timestamp,
    ) -> Result<bool, Failure<R>> {
        let mut changed = false;
        for (header, _) in row
            .columns
            .iter()
            .filter(|(_, target)| *target == ImportTarget::Property)
        {
            let (Some(definition), Some(cell)) = (
                properties.get(header),
                row.cells.get(header).and_then(|cell| known(cell)),
            ) else {
                continue;
            };
            let content = PropertyContent::Text(cell.to_owned());
            if let Some(value) = values.get_mut(&(id, *definition)) {
                if value.content != content {
                    value.content = content;
                    note(self.update_property_value(value.clone(), now), name, notes)?;
                    changed = true;
                }
            } else {
                let owner = PropertyValueOwner::Entity(id);
                let value = PropertyValue::new(owner, *definition, content, now);
                note(self.add_property_value(value), name, notes)?;
                changed = true;
            }
        }
        Ok(changed)
    }

    fn recorded(&mut self) -> Result<Recorded, Failure<R>> {
        let parents = self.list::<FamilyTie>()?;
        let memberships = self.list::<Membership>()?;
        let traits = self.list::<BeingTrait>()?;
        Ok(Recorded {
            parents: parents.into_iter().map(|t| (t.parent, t.child)).collect(),
            memberships: memberships
                .into_iter()
                .map(|m| (m.faction, m.member))
                .collect(),
            traits: traits
                .into_iter()
                .map(|t| (t.being, t.kind.to_string(), t.text))
                .collect(),
        })
    }

    /// Summary, description and tags of a character that was already there.
    fn import_text(
        &mut self,
        id: EntityId,
        row: &Row<'_>,
        now: Timestamp,
    ) -> Result<bool, Failure<R>> {
        let Some(mut entity) = self.find::<Entity>(&id)? else {
            return Ok(false);
        };
        let before = entity.clone();
        let summary = row.get(ImportTarget::Summary).join(" ");
        if !summary.is_empty() {
            entity.summary = summary;
        }
        let description = row.get(ImportTarget::Description).join("\n\n");
        if !description.is_empty() {
            entity.description = description;
        }
        for tag in row.get(ImportTarget::Tag) {
            if !entity.tags.iter().any(|have| *have == tag) {
                entity.tags.extend([tag]);
            }
        }
        let changed = entity != before;
        if changed {
            self.update_entity(entity, now)?;
        }
        Ok(changed)
    }

    fn import_profile(
        &mut self,
        names: &mut Known,
        id: EntityId,
        name: &str,
        row: &Row<'_>,
        notes: &mut Vec<ImportNote>,
        now: Timestamp,
    ) -> Result<bool, Failure<R>> {
        let before = self
            .find::<BeingProfile>(&id)?
            .unwrap_or_else(|| BeingProfile::new(id));
        let mut profile = before.clone();
        if let Some(gender) = row.get(ImportTarget::Gender).into_iter().next() {
            profile.gender = Some(gender);
        }
        if let Some(occupation) = row.get(ImportTarget::Occupation).into_iter().next() {
            profile.occupation = Some(occupation);
        }
        if let Some(species) = row.get(ImportTarget::Species).first() {
            profile.species = Some(self.named(names, "species", "species", species, now)?);
        }
        if let Some(city) = row.get(ImportTarget::Birthplace).first() {
            let new = !names.contains_key(&("place", city.to_lowercase()));
            let city = self.named(names, "place", "city", city, now)?;
            profile.birthplace = Some(city);
            if let (true, Some(region)) = (new, row.get(ImportTarget::Region).first()) {
                let region = self.named(names, "place", "region", region, now)?;
                if region != city {
                    let kind = TypeKey::from_static("geographic");
                    let inside = PlaceContainment::new(city, region, kind, now);
                    note(self.add_place_containment(inside), name, notes)?;
                }
            }
        }
        if profile == before {
            return Ok(false);
        }
        note(self.set_being_profile(profile), name, notes)?;
        Ok(true)
    }

    #[allow(clippy::too_many_arguments)] // One row's context; a struct would only rename it.
    fn import_ties(
        &mut self,
        names: &mut Known,
        recorded: &mut Recorded,
        id: EntityId,
        name: &str,
        row: &Row<'_>,
        existing: bool,
        notes: &mut Vec<ImportNote>,
        now: Timestamp,
    ) -> Result<bool, Failure<R>> {
        let mut changed = false;
        let had_parents = recorded.parents.iter().any(|(_, child)| *child == id);
        for parent in row.get(ImportTarget::Parent) {
            if !names.contains_key(&("being", parent.to_lowercase())) {
                notes.push(ImportNote {
                    code: "parent_created",
                    name: name.to_owned(),
                    detail: parent.clone(),
                });
            }
            let parent_id = self.named(names, "being", "character", &parent, now)?;
            if !recorded.parents.insert((parent_id, id)) {
                continue;
            }
            // The old parent stays, so the author is told to look.
            if existing && had_parents {
                notes.push(ImportNote {
                    code: "parent_added",
                    name: name.to_owned(),
                    detail: parent,
                });
            }
            let tie = FamilyTie::new(parent_id, id, TypeKey::from_static("biological"), now);
            note(self.add_family_tie(tie), name, notes)?;
            changed = true;
        }
        for faction in row.get(ImportTarget::Faction) {
            let faction = self.named(names, "faction", "faction", &faction, now)?;
            if recorded.memberships.insert((faction, id)) {
                let membership = Membership::new(faction, id, now);
                note(self.add_membership(membership), name, notes)?;
                changed = true;
            }
        }
        Ok(changed)
    }

    fn import_traits(
        &mut self,
        recorded: &mut Recorded,
        id: EntityId,
        name: &str,
        row: &Row<'_>,
        notes: &mut Vec<ImportNote>,
        now: Timestamp,
    ) -> Result<bool, Failure<R>> {
        let detail = row.get(ImportTarget::AbilityDetail).join(" ");
        let abilities = row.get(ImportTarget::Ability).into_iter().map(|ability| {
            let text = if detail.is_empty() {
                ability
            } else {
                format!("{ability}: {detail}")
            };
            ("ability", text)
        });
        let weaknesses = row
            .get(ImportTarget::Weakness)
            .into_iter()
            .map(|text| ("weakness", text));
        let mut changed = false;
        for (kind, text) in abilities.chain(weaknesses) {
            if recorded.traits.insert((id, kind.to_owned(), text.clone())) {
                let record = BeingTrait::new(id, TypeKey::from_static(kind), text, now);
                note(self.add_being_trait(record), name, notes)?;
                changed = true;
            }
        }
        Ok(changed)
    }

    fn known_entities(&mut self) -> Result<Known, Failure<R>> {
        let mut found = Known::new();
        let mut classes: BTreeMap<TypeKey, Option<&'static str>> = BTreeMap::new();
        for entity in self.list::<Entity>()? {
            let class = if let Some(class) = classes.get(&entity.entity_type) {
                *class
            } else {
                let chain: BTreeSet<String> = self
                    .type_chain(&entity.entity_type)?
                    .into_iter()
                    .map(|kind| kind.key.to_string())
                    .collect();
                let class = ["being", "species", "faction", "place"]
                    .into_iter()
                    .find(|class| chain.contains(*class));
                classes.insert(entity.entity_type.clone(), class);
                class
            };
            if let Some(class) = class {
                found.insert((class, entity.name.to_lowercase()), entity.id);
            }
        }
        Ok(found)
    }

    /// The entity of `class` called `name`, added as a `kind` if there is none.
    fn named(
        &mut self,
        names: &mut Known,
        class: &'static str,
        kind: &'static str,
        name: &str,
        now: Timestamp,
    ) -> Result<EntityId, Failure<R>> {
        let key = (class, name.to_lowercase());
        if let Some(id) = names.get(&key) {
            return Ok(*id);
        }
        let entity = Entity::new(TypeKey::from_static(kind), name, now);
        let id = self.add_entity(entity)?.id;
        names.insert(key, id);
        Ok(id)
    }

    /// The text property behind each `Property` column that has something in it, reusing one of
    /// the same name.
    fn import_properties(
        &mut self,
        columns: &[(String, ImportTarget)],
        rows: &[BTreeMap<String, String>],
    ) -> Result<Vec<(String, PropertyDefinitionId)>, Failure<R>> {
        let owner = PropertyOwner::EntityType(TypeKey::from_static("being"));
        let existing = self.list::<PropertyDefinition>()?;
        let mut keys: BTreeSet<String> = existing.iter().map(|d| d.key.to_string()).collect();
        let mut properties = Vec::new();
        for (header, _) in columns.iter().filter(|(_, t)| *t == ImportTarget::Property) {
            let filled = rows
                .iter()
                .any(|row| row.get(header).and_then(|cell| known(cell)).is_some());
            if !filled {
                continue;
            }
            let reused = existing.iter().find(|definition| {
                definition.owner == owner
                    && definition.data_type == PropertyDataType::Text
                    && definition.label.to_lowercase() == header.trim().to_lowercase()
            });
            let id = if let Some(definition) = reused {
                definition.id
            } else {
                let base = property_key(header);
                let mut key = base.clone();
                let mut suffix = 2;
                while !keys.insert(key.clone()) {
                    key = format!("{base}_{suffix}");
                    suffix += 1;
                }
                let definition = PropertyDefinition::custom(
                    owner.clone(),
                    TypeKey::new(&key).map_err(EditError::Domain)?,
                    header.trim(),
                    PropertyDataType::Text,
                );
                self.define_property_definition(definition)?.id
            };
            properties.push((header.clone(), id));
        }
        Ok(properties)
    }
}

/// A record the model refuses is reported and left out; the rest of the sheet still comes in.
fn note<T, E: std::error::Error>(
    result: Result<T, EditError<E>>,
    name: &str,
    notes: &mut Vec<ImportNote>,
) -> Result<(), EditError<E>> {
    match result {
        Ok(_) => Ok(()),
        Err(EditError::Domain(error)) => {
            notes.push(ImportNote {
                code: "rejected",
                name: name.to_owned(),
                detail: DomainError::to_string(&error),
            });
            Ok(())
        }
        Err(other) => Err(other),
    }
}
