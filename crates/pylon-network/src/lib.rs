use std::collections::{HashMap, HashSet};

use petgraph::Undirected;
use petgraph::graph::{Graph, NodeIndex};
use petgraph::visit::EdgeRef;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bus {
    pub id: String,
    pub name: String,
    pub kv: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub id: String,
    pub capacity_mw: f64,
}

#[derive(Debug, Error, PartialEq)]
pub enum GridError {
    #[error("bus id already exists: {0}")]
    DuplicateBus(String),
    #[error("line id already exists: {0}")]
    DuplicateLine(String),
    #[error("unknown bus id: {0}")]
    UnknownBus(String),
    #[error("line capacity must be positive for {line_id}: {capacity_mw}")]
    NonPositiveCapacity { line_id: String, capacity_mw: f64 },
}

#[derive(Debug, Default)]
pub struct Grid {
    graph: Graph<Bus, Line, Undirected>,
    buses_by_id: HashMap<String, NodeIndex>,
    line_ids: HashSet<String>,
}

impl Grid {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_bus(&mut self, bus: Bus) -> Result<(), GridError> {
        if self.buses_by_id.contains_key(&bus.id) {
            return Err(GridError::DuplicateBus(bus.id));
        }

        let id = bus.id.clone();
        let index = self.graph.add_node(bus);
        self.buses_by_id.insert(id, index);
        Ok(())
    }

    pub fn add_line(&mut self, from_bus: &str, to_bus: &str, line: Line) -> Result<(), GridError> {
        if line.capacity_mw <= 0.0 {
            return Err(GridError::NonPositiveCapacity {
                line_id: line.id,
                capacity_mw: line.capacity_mw,
            });
        }
        if self.line_ids.contains(&line.id) {
            return Err(GridError::DuplicateLine(line.id));
        }

        let from = self.node_index(from_bus)?;
        let to = self.node_index(to_bus)?;
        let line_id = line.id.clone();
        self.graph.add_edge(from, to, line);
        self.line_ids.insert(line_id);
        Ok(())
    }

    pub fn bus_count(&self) -> usize {
        self.graph.node_count()
    }

    pub fn line_count(&self) -> usize {
        self.graph.edge_count()
    }

    pub fn degree(&self, bus_id: &str) -> Result<usize, GridError> {
        let index = self.node_index(bus_id)?;
        Ok(self.graph.edges(index).count())
    }

    pub fn incident_capacity_mw(&self, bus_id: &str) -> Result<f64, GridError> {
        let index = self.node_index(bus_id)?;
        Ok(self
            .graph
            .edges(index)
            .map(|edge| edge.weight().capacity_mw)
            .sum())
    }

    pub fn n_minus_1_headroom_mw(&self, bus_id: &str) -> Result<f64, GridError> {
        let index = self.node_index(bus_id)?;
        let mut total = 0.0_f64;
        let mut largest = 0.0_f64;
        for edge in self.graph.edges(index) {
            let capacity = edge.weight().capacity_mw;
            total += capacity;
            largest = largest.max(capacity);
        }

        Ok(total - largest)
    }

    pub fn is_single_point_of_failure(&self, bus_id: &str) -> Result<bool, GridError> {
        let removed = self.node_index(bus_id)?;
        if self.graph.node_count() <= 2 {
            return Ok(false);
        }

        let before = self.component_count_excluding(None);
        let after = self.component_count_excluding(Some(removed));
        Ok(after > before)
    }

    fn node_index(&self, bus_id: &str) -> Result<NodeIndex, GridError> {
        self.buses_by_id
            .get(bus_id)
            .copied()
            .ok_or_else(|| GridError::UnknownBus(bus_id.to_string()))
    }

    fn component_count_excluding(&self, excluded: Option<NodeIndex>) -> usize {
        let mut visited = HashSet::new();
        let mut components = 0;

        for start in self.graph.node_indices() {
            if Some(start) == excluded || visited.contains(&start) {
                continue;
            }

            components += 1;
            let mut stack = vec![start];
            while let Some(node) = stack.pop() {
                if Some(node) == excluded || !visited.insert(node) {
                    continue;
                }

                for edge in self.graph.edges(node) {
                    let neighbor = edge.target();
                    if Some(neighbor) != excluded && !visited.contains(&neighbor) {
                        stack.push(neighbor);
                    }
                }
            }
        }

        components
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bus(id: &str) -> Bus {
        Bus {
            id: id.to_string(),
            name: format!("{id} bus"),
            kv: 500.0,
        }
    }

    fn line(id: &str, capacity_mw: f64) -> Line {
        Line {
            id: id.to_string(),
            capacity_mw,
        }
    }

    fn three_bus_chain() -> Grid {
        let mut grid = Grid::new();
        grid.add_bus(bus("a")).expect("bus a should be accepted");
        grid.add_bus(bus("b")).expect("bus b should be accepted");
        grid.add_bus(bus("c")).expect("bus c should be accepted");
        grid.add_line("a", "b", line("ab", 100.0))
            .expect("line ab should be accepted");
        grid.add_line("b", "c", line("bc", 75.0))
            .expect("line bc should be accepted");
        grid
    }

    #[test]
    fn builds_graph_and_counts_buses_and_lines() {
        let grid = three_bus_chain();

        assert_eq!(grid.bus_count(), 3);
        assert_eq!(grid.line_count(), 2);
    }

    #[test]
    fn incident_capacity_sums_line_ratings() {
        let grid = three_bus_chain();

        assert_eq!(grid.incident_capacity_mw("b"), Ok(175.0));
        assert_eq!(grid.incident_capacity_mw("a"), Ok(100.0));
    }

    #[test]
    fn n_minus_1_headroom_removes_largest_incident_line() {
        let grid = three_bus_chain();

        assert_eq!(grid.n_minus_1_headroom_mw("b"), Ok(75.0));
    }

    #[test]
    fn n_minus_1_headroom_for_single_line_bus_is_zero() {
        let grid = three_bus_chain();

        assert_eq!(grid.n_minus_1_headroom_mw("a"), Ok(0.0));
    }

    #[test]
    fn degree_counts_incident_lines() {
        let grid = three_bus_chain();

        assert_eq!(grid.degree("b"), Ok(2));
        assert_eq!(grid.degree("c"), Ok(1));
    }

    #[test]
    fn articulation_bus_is_single_point_of_failure() {
        let grid = three_bus_chain();

        assert_eq!(grid.is_single_point_of_failure("b"), Ok(true));
    }

    #[test]
    fn meshed_triangle_has_no_single_point_of_failure() {
        let mut grid = three_bus_chain();
        grid.add_line("a", "c", line("ac", 50.0))
            .expect("line ac should be accepted");

        assert_eq!(grid.is_single_point_of_failure("a"), Ok(false));
        assert_eq!(grid.is_single_point_of_failure("b"), Ok(false));
        assert_eq!(grid.is_single_point_of_failure("c"), Ok(false));
    }

    #[test]
    fn duplicate_bus_is_rejected_with_typed_error() {
        let mut grid = Grid::new();
        grid.add_bus(bus("a"))
            .expect("first bus should be accepted");

        assert_eq!(
            grid.add_bus(bus("a")),
            Err(GridError::DuplicateBus("a".to_string()))
        );
    }

    #[test]
    fn duplicate_line_is_rejected_with_typed_error() {
        let mut grid = three_bus_chain();

        assert_eq!(
            grid.add_line("a", "c", line("ab", 25.0)),
            Err(GridError::DuplicateLine("ab".to_string()))
        );
    }

    #[test]
    fn non_positive_capacity_is_rejected_with_typed_error() {
        let mut grid = Grid::new();
        grid.add_bus(bus("a")).expect("bus a should be accepted");
        grid.add_bus(bus("b")).expect("bus b should be accepted");

        assert_eq!(
            grid.add_line("a", "b", line("ab", 0.0)),
            Err(GridError::NonPositiveCapacity {
                line_id: "ab".to_string(),
                capacity_mw: 0.0
            })
        );
    }

    #[test]
    fn unknown_bus_is_rejected_with_typed_error() {
        let mut grid = Grid::new();
        grid.add_bus(bus("a")).expect("bus a should be accepted");

        assert_eq!(
            grid.add_line("a", "missing", line("am", 10.0)),
            Err(GridError::UnknownBus("missing".to_string()))
        );
        assert_eq!(
            grid.degree("missing"),
            Err(GridError::UnknownBus("missing".to_string()))
        );
    }
}
