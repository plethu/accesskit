use super::*;
use accesskit::{
    Action, ActionRequest, Node as NodeData, NodeId as LocalId, Point, Rect, TreeId,
    TreeInfo as TreeData,
};
use atspi_common::CoordType;
use std::{collections::HashMap, sync::Mutex};

const DEPTH: u64 = 24;
const ROWS: u64 = 400;
const LIST: LocalId = LocalId(DEPTH + 1);

/// The interfaces each node has registered and not yet unregistered.
#[derive(Clone, Default)]
struct Ledger(Arc<Mutex<HashMap<FullNodeId, u32>>>);
impl Ledger {
    fn registered(&self) -> HashMap<FullNodeId, u32> {
        self.0.lock().unwrap().clone()
    }
}
impl AdapterCallback for Ledger {
    fn register_interfaces(&self, _: &Adapter, id: FullNodeId, interfaces: InterfaceSet) {
        if interfaces.bits() != 0 {
            *self.0.lock().unwrap().entry(id).or_default() |= interfaces.bits();
        }
    }
    fn unregister_interfaces(&self, _: &Adapter, id: FullNodeId, interfaces: InterfaceSet) {
        let mut registered = self.0.lock().unwrap();
        if let Some(bits) = registered.get_mut(&id) {
            *bits &= !interfaces.bits();
            if *bits == 0 {
                registered.remove(&id);
            }
        }
    }
    fn emit_event(&self, _: &Adapter, _: Event) {}
}
struct Actions;
impl ActionHandler for Actions {
    fn do_action(&mut self, _: ActionRequest) {}
}

/// A clipped list of selectable, clickable rows starting at `first`, below a deep chain of
/// containers; rows past the clip leave the exposed tree.
fn rows(first: u64) -> Vec<(LocalId, NodeData)> {
    let mut list = NodeData::new(Role::ListBox);
    list.set_clips_children();
    list.add_child_action(Action::Click);
    list.set_bounds(Rect::new(0., 0., 1000., 1000.));
    list.set_children((first..first + ROWS).map(LocalId).collect::<Vec<_>>());
    let mut nodes = vec![(LIST, list)];
    for (index, id) in (first..first + ROWS).enumerate() {
        let mut row = NodeData::new(Role::ListBoxOption);
        row.set_label(format!("Line {id}"));
        row.set_selected(index % 10 == 0);
        let y = index as f64 * 30.;
        row.set_bounds(Rect::new(0., y, 1000., y + 30.));
        nodes.push((LocalId(id), row));
    }
    nodes
}

fn manuscript(first: u64) -> Vec<(LocalId, NodeData)> {
    let mut window = NodeData::new(Role::Window);
    window.set_children(vec![LocalId(1)]);
    let mut nodes = vec![(LocalId(0), window)];
    for id in 1..=DEPTH {
        let mut container = NodeData::new(Role::Group);
        container.set_children(vec![LocalId(id + 1)]);
        nodes.push((LocalId(id), container));
    }
    nodes.extend(rows(first));
    nodes
}

fn adapter_for(nodes: Vec<(LocalId, NodeData)>, ledger: Ledger) -> Adapter {
    Adapter::new(
        &AppContext::new(None),
        ledger,
        TreeUpdate {
            nodes,
            tree: Some(TreeData::new(LocalId(0))),
            tree_id: TreeId::ROOT,
            focus: LocalId(0),
        },
        false,
        WindowBounds::default(),
        Actions,
    )
}

fn list_id(adapter: &Adapter) -> FullNodeId {
    let tree = adapter.context.read_tree();
    let mut node = tree.state().root();
    for _ in 0..=DEPTH {
        node = node.children().next().unwrap();
    }
    node.id()
}

/// The interfaces of every node the uncached filter exposes.
fn expected_registrations(adapter: &Adapter) -> HashMap<FullNodeId, u32> {
    let tree = adapter.context.read_tree();
    let state = tree.state();
    exposed(adapter)
        .into_iter()
        .map(|id| {
            let node = state.node_by_id(id).unwrap();
            let interfaces = NodeWrapper(&node, &crate::filters::filter).interfaces();
            (id, interfaces.bits())
        })
        .collect()
}

/// Every node the uncached filter exposes.
fn exposed(adapter: &Adapter) -> HashSet<FullNodeId> {
    let tree = adapter.context.read_tree();
    let mut pending = vec![tree.state().root()];
    let mut exposed = HashSet::new();
    while let Some(node) = pending.pop() {
        if accesskit_consumer::common_filter_reachable(&node) == FilterResult::Include {
            exposed.insert(node.id());
        }
        pending.extend(node.children());
    }
    exposed
}

#[test]
fn registering_a_tree_never_filters_uncached() {
    let ledger = Ledger::default();
    crate::filters::take_filter_calls();
    let adapter = adapter_for(manuscript(100), ledger.clone());
    assert_eq!(crate::filters::take_filter_calls(), 0);
    assert_eq!(ledger.registered(), expected_registrations(&adapter));
}

#[test]
fn listing_children_never_filters_uncached() {
    let adapter = adapter_for(manuscript(100), Ledger::default());
    let list = PlatformNode::new(&adapter.context, adapter.id, list_id(&adapter));
    crate::filters::take_filter_calls();
    let children: Vec<FullNodeId> = list.map_children(|id| id).unwrap();
    let count = list.child_count().unwrap();
    let index = PlatformNode::new(&adapter.context, adapter.id, children[3])
        .index_in_parent()
        .unwrap();
    assert_eq!(crate::filters::take_filter_calls(), 0);

    let exposed = exposed(&adapter);
    let expected: Vec<FullNodeId> = {
        let tree = adapter.context.read_tree();
        let list = tree.state().node_by_id(list_id(&adapter)).unwrap();
        list.children()
            .map(|row| row.id())
            .filter(|id| exposed.contains(id))
            .collect()
    };
    assert!(expected.len() > 3 && expected.len() < ROWS as usize);
    assert_eq!(children, expected);
    assert_eq!(count as usize, expected.len());
    assert_eq!(index, 3);
}

#[test]
fn replacing_every_row_never_filters_uncached() {
    let ledger = Ledger::default();
    let mut adapter = adapter_for(manuscript(100), ledger.clone());
    crate::filters::take_filter_calls();
    adapter.update(TreeUpdate {
        nodes: rows(100 + ROWS),
        tree: None,
        tree_id: TreeId::ROOT,
        focus: LocalId(0),
    });
    assert_eq!(crate::filters::take_filter_calls(), 0);
    assert_eq!(ledger.registered(), expected_registrations(&adapter));
}

// Each tree state has its own cache: a row leaving the tree is judged by the list as it was,
// including the click action it inherits, not as the same update leaves it.
#[test]
fn removing_rows_while_hiding_their_list_unregisters_them() {
    let ledger = Ledger::default();
    let mut adapter = adapter_for(manuscript(100), ledger.clone());
    let kept = 100 + ROWS / 2..100 + ROWS;
    let mut nodes: Vec<_> = rows(100)
        .into_iter()
        .filter(|(id, _)| *id == LIST || kept.contains(&id.0))
        .collect();
    let list = &mut nodes[0].1;
    list.set_hidden();
    list.set_children(kept.map(LocalId).collect::<Vec<_>>());
    adapter.update(TreeUpdate {
        nodes,
        tree: None,
        tree_id: TreeId::ROOT,
        focus: LocalId(0),
    });
    assert_eq!(ledger.registered(), expected_registrations(&adapter));
}

#[test]
fn hit_testing_and_selection_never_filter_uncached() {
    let adapter = adapter_for(manuscript(100), Ledger::default());
    let list = PlatformNode::new(&adapter.context, adapter.id, list_id(&adapter));
    crate::filters::take_filter_calls();
    let hit = list
        .accessible_at_point(10, 995, CoordType::Window)
        .unwrap();
    let selected = list.n_selected_children().unwrap();
    let first_selected = list.selected_child(1).unwrap();
    let is_selected = list.is_child_selected(10).unwrap();
    assert_eq!(crate::filters::take_filter_calls(), 0);

    let exposed = exposed(&adapter);
    let tree = adapter.context.read_tree();
    let rows: Vec<_> = tree
        .state()
        .node_by_id(list_id(&adapter))
        .unwrap()
        .children()
        .filter(|row| exposed.contains(&row.id()))
        .collect();
    let selected_rows: Vec<_> = rows
        .iter()
        .filter(|row| row.is_selected() == Some(true))
        .collect();
    let under_point = rows
        .iter()
        .find(|row| row.raw_bounds().unwrap().contains(Point::new(10., 995.)));
    assert_eq!(hit, under_point.map(|row| row.id()));
    assert_eq!(selected as usize, selected_rows.len());
    assert_eq!(first_selected, Some(selected_rows[1].id()));
    assert!(is_selected);
}

// A kept row's interfaces come from its filtered parent, which this update changes from the
// list to the group above it.
#[test]
fn kept_rows_unregister_the_action_their_old_parent_gave_them() {
    let ledger = Ledger::default();
    let mut adapter = adapter_for(manuscript(100), ledger.clone());
    let mut nodes = rows(100);
    nodes[0].1.set_role(Role::GenericContainer);
    for (_, row) in &mut nodes[1..] {
        row.set_label("Edited");
    }
    adapter.update(TreeUpdate {
        nodes,
        tree: None,
        tree_id: TreeId::ROOT,
        focus: LocalId(0),
    });
    assert_eq!(ledger.registered(), expected_registrations(&adapter));
}
