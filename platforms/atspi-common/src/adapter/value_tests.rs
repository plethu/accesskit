use super::*;
use crate::Property;
use accesskit::{ActionRequest, Node as NodeData, NodeId as LocalId, Tree as TreeData, TreeId};
use std::sync::Mutex;

#[derive(Clone, Default)]
struct Values(Arc<Mutex<Vec<f64>>>);
impl AdapterCallback for Values {
    fn register_interfaces(&self, _: &Adapter, _: NodeId, _: InterfaceSet) {}
    fn unregister_interfaces(&self, _: &Adapter, _: NodeId, _: InterfaceSet) {}
    fn emit_event(&self, _: &Adapter, event: Event) {
        if let Event::Object {
            event: ObjectEvent::PropertyChanged(Property::Value(value)),
            ..
        } = event
        {
            self.0.lock().unwrap().push(value);
        }
    }
}
struct Actions;
impl ActionHandler for Actions {
    fn do_action(&mut self, _: ActionRequest) {}
}

fn slider(value: f64, text: Option<&str>) -> NodeData {
    let mut slider = NodeData::new(Role::Slider);
    slider.set_label("Position");
    slider.set_numeric_value(value);
    slider.set_min_numeric_value(0.0);
    slider.set_max_numeric_value(8.0);
    if let Some(text) = text {
        slider.set_value(text);
    }
    slider
}

fn update(node: NodeData) -> TreeUpdate {
    TreeUpdate {
        nodes: vec![(LocalId(1), node)],
        tree: None,
        tree_id: TreeId::ROOT,
        focus: LocalId(0),
    }
}

/// An adapter over a window holding `node`, the values it has announced,
/// and the node.
fn window(node: NodeData) -> (Adapter, Values, NodeId) {
    let mut root = NodeData::new(Role::Window);
    root.set_children(vec![LocalId(1)]);
    let values = Values::default();
    let adapter = Adapter::new(
        &AppContext::new(None),
        values.clone(),
        TreeUpdate {
            nodes: vec![(LocalId(0), root), (LocalId(1), node)],
            tree: Some(TreeData::new(LocalId(0))),
            tree_id: TreeId::ROOT,
            focus: LocalId(0),
        },
        false,
        WindowBounds::default(),
        Actions,
    );
    let id = adapter
        .context
        .read_tree()
        .state()
        .root()
        .children()
        .next()
        .unwrap()
        .id();
    (adapter, values, id)
}

fn change(adapter: &Adapter, node: NodeData) {
    let mut handler = AdapterChangeHandler::new(adapter);
    adapter
        .context
        .tree
        .write()
        .unwrap()
        .update_and_process_changes(update(node), &mut handler);
}

#[test]
fn a_value_has_its_text_beside_its_number() {
    let (adapter, _, id) = window(slider(2.0, Some("2 seconds of 8")));
    let node = adapter.platform_node(id);
    assert_eq!(node.value_text().unwrap(), "2 seconds of 8");
    assert_eq!(node.current_value().unwrap(), 2.0);
    let (adapter, _, id) = window(slider(2.0, None));
    assert_eq!(adapter.platform_node(id).value_text().unwrap(), "");
}

#[test]
fn a_change_of_the_text_alone_announces_the_value() {
    let (adapter, values, _) = window(slider(2.0, Some("2 seconds of 8")));
    change(&adapter, slider(2.0, Some("2 seconds of 9")));
    change(&adapter, slider(2.0, Some("2 seconds of 9")));
    change(&adapter, slider(3.0, Some("3 seconds of 9")));
    assert_eq!(*values.0.lock().unwrap(), [2.0, 3.0]);
}
