use crate::globals::demands::operation::Operation;
use crate::logic::graph::graph::Graph;

pub struct GraphTranslation<'a> {
    graph: &'a Graph,
}

impl<'a> GraphTranslation<'a> {
    pub fn new(graph: &'a Graph) -> GraphTranslation<'a> {
        GraphTranslation { graph }
    }

    pub fn translate_operation(&mut self, operation: &Operation) {

    }

    fn translate_discharge_node(&self, discharge_node: usize) -> usize {


        // TODO
        return 0
    }

    fn translate_container_node(&self, container_node: usize) -> usize {

        // TODO
        return 0
    }

    fn translate_storage_node(&self, storage_node: usize) -> usize {

        // TODO
        return 0
    }
}