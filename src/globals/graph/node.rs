enum NodeType {
    Storage,
    DispatchZone,
    Crossing
}

enum NodeState {
    Wait,
    Go
}

pub struct Node {
    node_id: i32,
    node_type: NodeType,
}

impl Node {
    fn new(node_id: i32, node_type: NodeType) -> Node {
        Node { node_id, node_type }
    }
}