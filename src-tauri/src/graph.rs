//! Exploring the neighborhood of an entity as a graph.

use std::collections::BTreeMap;

use ontara_core::{
    BeingProfile, EntityId, FamilyTie, Gender, GraphEdge, GraphQuery, Kin, MAX_GRAPH_NODES,
    Partnership, Reader, TypeKey, explore, relatives,
};
use serde::Serialize;

use crate::entity::{EntityRef, resolve, type_labels};
use crate::workspace::{CommandError, Workspace};

// Tauri hands commands owned, deserialized arguments and `State`, so they cannot be borrowed.
#[allow(clippy::needless_pass_by_value)]
pub mod commands;

/// An entity of the graph and how many steps it is from the center.
///
/// Mirrored by `src/features/graph/api/graph-api.ts`.
#[derive(Debug, Serialize)]
pub struct GraphNodeView {
    #[serde(flatten)]
    pub entity: EntityRef,
    pub distance: u8,
}

#[derive(Debug, Serialize)]
pub struct GraphView {
    pub center: EntityId,
    pub nodes: Vec<GraphNodeView>,
    pub edges: Vec<GraphEdge>,
    pub truncated: bool,
    /// The most entities a graph shows.
    pub limit: usize,
}

pub fn neighborhood(workspace: &Workspace, query: &GraphQuery) -> Result<GraphView, CommandError> {
    workspace.read(|project| {
        let reader = project.reader();
        let labels = type_labels(&reader)?;
        // The center must exist; asking for the graph of a removed entity is a mistake.
        resolve(&reader, &labels, &query.center)?;
        let graph = explore(&reader, query)?;
        let nodes = graph
            .nodes
            .iter()
            .map(|node| {
                Ok(GraphNodeView {
                    entity: resolve(&reader, &labels, &node.entity)?,
                    distance: node.distance,
                })
            })
            .collect::<Result<Vec<_>, CommandError>>()?;
        Ok(GraphView {
            center: graph.center,
            nodes,
            edges: graph.edges,
            truncated: graph.truncated,
            limit: MAX_GRAPH_NODES,
        })
    })
}

/// One person of a family tree. Mirrored by `src/features/graph/api/graph-api.ts`.
#[derive(Debug, Serialize)]
pub struct RelativeView {
    #[serde(flatten)]
    pub entity: EntityRef,
    pub generation: i8,
    pub kin: Kin,
    pub gender: Option<Gender>,
}

#[derive(Debug, Serialize)]
pub struct ParentLink {
    pub parent: EntityId,
    pub child: EntityId,
    pub tie: TypeKey,
}

#[derive(Debug, Serialize)]
pub struct FamilyTreeView {
    pub members: Vec<RelativeView>,
    pub parents: Vec<ParentLink>,
    pub partners: Vec<(EntityId, EntityId)>,
}

pub fn family_tree(workspace: &Workspace, focus: EntityId) -> Result<FamilyTreeView, CommandError> {
    workspace.read(|project| {
        let reader = project.reader();
        let labels = type_labels(&reader)?;
        resolve(&reader, &labels, &focus)?;
        let ties = Reader::<FamilyTie>::list(&reader)?;
        let partnerships = Reader::<Partnership>::list(&reader)?;
        let genders: BTreeMap<EntityId, Gender> = Reader::<BeingProfile>::list(&reader)?
            .into_iter()
            .filter_map(|profile| Some((profile.entity, Gender::from_words(&profile.gender?)?)))
            .collect();
        let mut members = relatives(focus, &ties, &partnerships)
            .into_iter()
            .map(|relative| {
                Ok(RelativeView {
                    entity: resolve(&reader, &labels, &relative.entity)?,
                    generation: relative.generation,
                    kin: relative.kin,
                    gender: genders.get(&relative.entity).copied(),
                })
            })
            .collect::<Result<Vec<_>, CommandError>>()?;
        members.sort_by_key(|member| member.entity.name.to_lowercase());
        let shown = |id: &EntityId| members.iter().any(|member| member.entity.id == *id);
        let parents = ties
            .into_iter()
            .filter(|tie| shown(&tie.parent) && shown(&tie.child))
            .map(|tie| ParentLink {
                parent: tie.parent,
                child: tie.child,
                tie: tie.kind,
            })
            .collect();
        let partners = partnerships
            .iter()
            .filter(|pair| shown(&pair.first) && shown(&pair.second))
            .map(|pair| (pair.first, pair.second))
            .collect();
        Ok(FamilyTreeView {
            members,
            parents,
            partners,
        })
    })
}

#[cfg(test)]
#[allow(clippy::expect_used)] // Fixtures fail the test loudly.
mod tests {
    use ontara_core::{
        FamilyTie, GraphEdgeKind, Lifecycle, Membership, Temporal, Timestamp, TypeKey,
    };

    use super::*;
    use crate::entity::{NewEntity, create};
    use crate::relationship::{RelationshipInput, save};
    use crate::workspace::fixture::workspace_with_project;

    fn entity(workspace: &Workspace, entity_type: &str, name: &str) -> EntityId {
        create(
            workspace,
            NewEntity {
                entity_type: TypeKey::new(entity_type).expect("a valid key"),
                name: name.to_owned(),
                summary: String::new(),
                description: String::new(),
                tags: std::collections::BTreeSet::new(),
                canon_state: None,
            },
        )
        .expect("creates")
        .id
    }

    #[test]
    fn the_graph_resolves_each_entity_and_filters_by_relationship_type() {
        let (_directory, workspace) = workspace_with_project();
        let ayla = entity(&workspace, "character", "Ayla");
        let orin = entity(&workspace, "character", "Orin");
        let mara = entity(&workspace, "character", "Mara");
        for (kind, target) in [("mentor_of", orin), ("friend_of", mara)] {
            let _ = save(
                &workspace,
                RelationshipInput {
                    id: None,
                    relationship_type: TypeKey::new(kind).expect("a valid key"),
                    source: ayla,
                    target,
                    qualifier: None,
                    context: None,
                    lifecycle: Lifecycle::Active,
                    period: Temporal::Unconstrained,
                    note: None,
                },
            );
        }

        let mut query = GraphQuery::around(ayla);
        query
            .relationship_types
            .insert(TypeKey::new("mentor_of").expect("a valid key"));
        let graph = neighborhood(&workspace, &query).expect("explores");

        let names: Vec<_> = graph
            .nodes
            .iter()
            .map(|node| node.entity.name.as_str())
            .collect();
        assert_eq!(names, ["Ayla", "Orin"]);
        assert!(matches!(
            graph.edges[0].kind,
            GraphEdgeKind::Relationship { .. }
        ));
    }

    #[test]
    fn family_ties_and_memberships_are_edges_the_author_can_switch_off() {
        let (_directory, workspace) = workspace_with_project();
        let ayla = entity(&workspace, "character", "Ayla");
        let bren = entity(&workspace, "character", "Bren");
        let order = entity(&workspace, "faction", "The Order");
        workspace
            .record("dossier.save", |project| {
                let now = Timestamp::now();
                let kind = TypeKey::new("biological").expect("a valid key");
                project.edit(|editor| {
                    editor.add_family_tie(FamilyTie::new(bren, ayla, kind, now))?;
                    editor.add_membership(Membership::new(order, ayla, now))
                })?;
                Ok(())
            })
            .expect("records");

        let mut query = GraphQuery::around(ayla);
        let graph = neighborhood(&workspace, &query).expect("explores");
        assert!(
            graph.edges.iter().any(
                |edge| edge.source == bren && matches!(edge.kind, GraphEdgeKind::Parent { .. })
            )
        );
        assert!(
            graph
                .edges
                .iter()
                .any(|edge| edge.target == order && edge.kind == GraphEdgeKind::Membership)
        );

        query.include_family = false;
        query.include_factions = false;
        assert!(
            neighborhood(&workspace, &query)
                .expect("explores")
                .edges
                .is_empty()
        );
    }

    #[test]
    fn exploring_an_entity_that_does_not_exist_is_a_not_found_failure() {
        let (_directory, workspace) = workspace_with_project();

        let error = neighborhood(&workspace, &GraphQuery::around(EntityId::generate()))
            .expect_err("nothing there");

        assert_eq!(error.code, "not_found");
    }
}
