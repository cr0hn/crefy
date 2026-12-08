use petgraph::{
    algo::kosaraju_scc,
    graph::{DiGraph, NodeIndex},
    Direction,
};
use std::collections::BTreeSet;

// Enumerate elementary directed cycles once, with the smallest node first.
pub fn elementary(
    graph: &DiGraph<String, ()>,
    excluded: &BTreeSet<NodeIndex>,
) -> Vec<Vec<NodeIndex>> {
    let mut filtered = DiGraph::<NodeIndex, ()>::new();
    let mut mapped = vec![None; graph.node_count()];
    for node in graph.node_indices().filter(|n| !excluded.contains(n)) {
        mapped[node.index()] = Some(filtered.add_node(node));
    }
    for edge in graph.raw_edges() {
        if let (Some(source), Some(target)) =
            (mapped[edge.source().index()], mapped[edge.target().index()])
        {
            filtered.add_edge(source, target, ());
        }
    }
    let mut component_for = vec![None; graph.node_count()];
    for (id, component) in kosaraju_scc(&filtered).into_iter().enumerate() {
        if component.len() > 1 || filtered.find_edge(component[0], component[0]).is_some() {
            for node in component {
                component_for[filtered[node].index()] = Some(id);
            }
        }
    }
    let mut cycles = Vec::new();
    for start in graph.node_indices().filter(|n| !excluded.contains(n)) {
        let Some(component) = component_for[start.index()] else {
            continue;
        };
        let mut path = vec![start];
        let mut visited = BTreeSet::from([start]);
        let neighbors = |node| {
            let mut list: Vec<_> = graph
                .neighbors_directed(node, Direction::Outgoing)
                .filter(|n| *n >= start && component_for[n.index()] == Some(component))
                .collect();
            list.sort();
            list.dedup();
            list.into_iter()
        };
        let mut stack = vec![neighbors(start)];
        while let Some(iter) = stack.last_mut() {
            if let Some(next) = iter.next() {
                if next == start {
                    let mut cycle = path.clone();
                    cycle.push(start);
                    cycles.push(cycle);
                } else if visited.insert(next) {
                    path.push(next);
                    stack.push(neighbors(next));
                }
            } else {
                stack.pop();
                if let Some(node) = path.pop() {
                    visited.remove(&node);
                }
            }
        }
    }
    cycles
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_distinct_cycles_in_one_component() {
        let mut g = DiGraph::new();
        let a = g.add_node("a".into());
        let b = g.add_node("b".into());
        let c = g.add_node("c".into());
        for (x, y) in [(a, b), (b, a), (a, c), (c, a)] {
            g.add_edge(x, y, ());
        }
        assert_eq!(
            elementary(&g, &BTreeSet::new()),
            vec![vec![a, b, a], vec![a, c, a]]
        );
    }
}
