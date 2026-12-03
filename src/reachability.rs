//! Reverse breadth-first traversal shared by the graph adapter and proofs.

/// Returns the next vertex on a shortest path to a seed. Seeds point to
/// themselves. Absorbing vertices cannot be traversed as predecessors.
pub(crate) fn reverse_paths<I, F, S>(
    node_count: usize,
    seeds: impl IntoIterator<Item = usize>,
    mut predecessors: F,
    mut is_absorbing: S,
) -> Vec<Option<usize>>
where
    I: Iterator<Item = usize>,
    F: FnMut(usize) -> I,
    S: FnMut(usize) -> bool,
{
    let mut next = vec![None; node_count];
    let mut queue = Vec::new();
    for seed in seeds {
        if next[seed].is_none() {
            next[seed] = Some(seed);
            queue.push(seed);
        }
    }
    let mut head = 0;
    while head < queue.len() {
        let node = queue[head];
        head += 1;
        for previous in predecessors(node) {
            if !is_absorbing(previous) && next[previous].is_none() {
                next[previous] = Some(node);
                queue.push(previous);
            }
        }
    }
    next
}

#[cfg(kani)]
mod verification {
    use super::reverse_paths;

    /// Exhaustively check all directed two-vertex graphs and absorbing sets.
    /// Vertex 1 is the only seed, including when it is marked absorbing.
    #[kani::proof]
    #[kani::unwind(3)]
    fn reverse_paths_match_two_vertex_graphs() {
        let edges: u8 = kani::any();
        let absorbing: u8 = kani::any();
        kani::assume(edges < 16);
        kani::assume(absorbing < 4);
        let is_absorbing = |node: usize| absorbing & (1 << node) != 0;
        let has_edge = |from: usize, to: usize| edges & (1 << (from * 2 + to)) != 0;
        let next = reverse_paths(
            2,
            [1],
            |node| (0..2).filter(move |&previous| has_edge(previous, node)),
            is_absorbing,
        );
        assert_eq!(next[1], Some(1));
        assert_eq!(
            next[0],
            if !is_absorbing(0) && has_edge(0, 1) {
                Some(1)
            } else {
                None
            }
        );
    }
}

#[cfg(test)]
mod tests {
    use super::reverse_paths;

    #[test]
    fn agrees_with_transitive_closure_for_all_three_vertex_graphs() {
        const N: usize = 3;
        for edges in 0_u16..(1 << (N * N)) {
            for absorbing in 0_u8..(1 << N) {
                for seed in 0..N {
                    let has_edge = |from: usize, to: usize| edges & (1 << (from * N + to)) != 0;
                    let blocked = |node: usize| absorbing & (1 << node) != 0;
                    let mut reachable = [[false; N]; N];
                    for (from, row) in reachable.iter_mut().enumerate() {
                        for (to, cell) in row.iter_mut().enumerate() {
                            *cell = !blocked(from) && has_edge(from, to);
                        }
                    }
                    for via in 0..N {
                        for from in 0..N {
                            for to in 0..N {
                                reachable[from][to] |= reachable[from][via] && reachable[via][to];
                            }
                        }
                    }
                    let next = reverse_paths(
                        N,
                        [seed],
                        |node| (0..N).filter(move |&previous| has_edge(previous, node)),
                        blocked,
                    );
                    for (source, row) in reachable.iter().enumerate() {
                        assert_eq!(next[source].is_some(), source == seed || row[seed]);
                        if source != seed {
                            let mut node = source;
                            for _ in 0..N {
                                if let Some(step) = next[node] {
                                    if step == node {
                                        break;
                                    }
                                    assert!(has_edge(node, step));
                                    assert!(!blocked(node));
                                    node = step;
                                } else {
                                    break;
                                }
                            }
                            if next[source].is_some() {
                                assert_eq!(node, seed);
                            }
                        }
                    }
                }
            }
        }
    }
}
