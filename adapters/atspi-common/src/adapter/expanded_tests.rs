use super::*;
use accesskit::{ActionRequest, Node as NodeData, NodeId as LocalId, TreeId, TreeInfo as TreeData};
use std::sync::Mutex;

#[derive(Clone, Default)]
struct States(Arc<Mutex<Vec<(State, bool)>>>);
impl AdapterCallback for States {
    fn register_interfaces(&self, _: &Adapter, _: FullNodeId, _: InterfaceSet) {}
    fn unregister_interfaces(&self, _: &Adapter, _: FullNodeId, _: InterfaceSet) {}
    fn emit_event(&self, _: &Adapter, event: Event) {
        if let Event::Object {
            event: ObjectEvent::StateChanged(state, value),
            ..
        } = event
        {
            self.0.lock().unwrap().push((state, value));
        }
    }
}
struct Actions;
impl ActionHandler for Actions {
    fn do_action(&mut self, _: ActionRequest) {}
}

fn disclosure(expanded: Option<bool>) -> NodeData {
    let mut button = NodeData::new(Role::Button);
    button.set_label("Scene");
    if let Some(expanded) = expanded {
        button.set_expanded(expanded);
    }
    button
}

/// Moves the button from `before` to `after` and returns the state changes it announced.
fn announced(before: Option<bool>, after: Option<bool>) -> Vec<(State, bool)> {
    let mut root = NodeData::new(Role::Window);
    root.set_children(vec![LocalId(1)]);
    let states = States::default();
    let adapter = Adapter::new(
        &AppContext::new(None),
        states.clone(),
        TreeUpdate {
            nodes: vec![(LocalId(0), root), (LocalId(1), disclosure(before))],
            tree: Some(TreeData::new(LocalId(0))),
            tree_id: TreeId::ROOT,
            focus: LocalId(0),
        },
        false,
        WindowBounds::default(),
        Actions,
    );
    let mut handler = AdapterChangeHandler::new(&adapter);
    adapter
        .context
        .tree
        .write()
        .unwrap()
        .update_and_process_changes(
            TreeUpdate {
                nodes: vec![(LocalId(1), disclosure(after))],
                tree: None,
                tree_id: TreeId::ROOT,
                focus: LocalId(0),
            },
            &mut handler,
        );
    let mut announced = states.0.lock().unwrap().clone();
    announced.sort_by_key(|(state, _)| *state as u32);
    announced
}

#[test]
fn opening_a_disclosure_announces_expanded() {
    assert_eq!(
        announced(Some(false), Some(true)),
        [(State::Expanded, true)]
    );
    assert_eq!(
        announced(Some(true), Some(false)),
        [(State::Expanded, false)]
    );
}

#[test]
fn only_a_disclosure_is_expandable() {
    assert_eq!(
        announced(None, Some(true)),
        [(State::Expandable, true), (State::Expanded, true)]
    );
    assert_eq!(announced(Some(false), None), [(State::Expandable, false)]);
}
