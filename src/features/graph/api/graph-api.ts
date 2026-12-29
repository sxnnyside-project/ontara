import { call } from '@/shared/backend';
import type { EntityId, EntityRef, TypeKey } from '@/shared/model';

/** What to explore. Mirrors `GraphQuery` in `ontara-core`. */
export interface GraphQuery {
  center: EntityId;
  /** Steps away from the center, 1 to 4. */
  depth: number;
  /** Only follow these relationship types; empty follows all of them. */
  relationship_types: TypeKey[];
  include_events: boolean;
  include_family: boolean;
  include_factions: boolean;
}

/** What an edge stands for. Mirrors `GraphEdgeKind`. */
export type GraphEdgeKind =
  | { via: 'relationship'; relationship: string; relationship_type: TypeKey }
  | { via: 'participation'; role: string }
  | { via: 'location' }
  | { via: 'parent'; tie: TypeKey }
  | { via: 'partnership'; partnership: TypeKey }
  | { via: 'membership' };

/** A directed edge between two entities of the graph. Mirrors `GraphEdge`. */
export type GraphEdge = { source: EntityId; target: EntityId } & GraphEdgeKind;

/** An entity of the graph and its distance from the center. Mirrors `GraphNodeView`. */
export type GraphNode = EntityRef & { distance: number };

/** Mirrors `GraphView` in `src-tauri/src/graph.rs`. */
export interface Graph {
  center: EntityId;
  nodes: GraphNode[];
  edges: GraphEdge[];
  truncated: boolean;
  limit: number;
}

export function exploreGraph(query: GraphQuery): Promise<Graph> {
  return call('explore_graph', { query });
}

/** What a relative is to the focus. Mirrors `Kin` in `ontara-core`. */
export type Kin =
  | 'focus'
  | 'spouse'
  | 'partner'
  | 'parent'
  | 'grandparent'
  | 'great_grandparent'
  | 'child'
  | 'grandchild'
  | 'great_grandchild'
  | 'sibling'
  | 'half_sibling'
  | 'uncle_aunt'
  | 'niece_nephew'
  | 'cousin'
  | 'co_parent';

/** Mirrors `RelativeView` in `src-tauri/src/graph.rs`. */
export type Relative = EntityRef & {
  generation: number;
  kin: Kin;
  gender: 'male' | 'female' | null;
};

/** Mirrors `FamilyTreeView` in `src-tauri/src/graph.rs`. */
export interface FamilyTree {
  members: Relative[];
  parents: { parent: EntityId; child: EntityId; tie: TypeKey }[];
  partners: [EntityId, EntityId][];
}

export function getFamilyTree(entity: EntityId): Promise<FamilyTree> {
  return call('get_family_tree', { entity });
}
