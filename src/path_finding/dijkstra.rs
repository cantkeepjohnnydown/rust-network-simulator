use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn run(adj: &[Vec<(usize, u64)>], source: usize) -> Vec<u64> {
    let mut dist: Vec<u64> = vec![u64::MAX; adj.len()];
    dist[source] = 0;

    let mut min_queue = BinaryHeap::with_capacity(adj.len());
    min_queue.push(Reverse((0, source)));

    while min_queue.len() > 0 {
        let Reverse((cost, node)) = min_queue.pop().unwrap();
        if cost > dist[node] {
            continue;
        }
        for adjacency in adj[node].iter() {
            let alt = adjacency.1 + cost;
            if dist[adjacency.0] <= alt {
                continue;
            }
            dist[adjacency.0] = alt;
            min_queue.push(Reverse((alt, adjacency.0)));
        }
    }
    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_shortest_distances() {
        let fully_connected_graph = vec![
            vec![(1, 4), (2, 10)],
            vec![(0, 4), (2, 2)],
            vec![(0, 10), (1, 2)],
        ];
        assert_eq!(run(&fully_connected_graph, 0), vec![0, 4, 6]);
    }

    #[test]
    fn no_path_returns_max() {
        let unconnected_graph = vec![vec![], vec![], vec![]];
        assert_eq!(run(&unconnected_graph, 0), vec![0, u64::MAX, u64::MAX]);
    }

    #[test]
    fn two_sources_report_same_distances() {
        let graph = vec![
            vec![(1, 3), (2, 9)],
            vec![(0, 3), (2, 4)],
            vec![(0, 9), (1, 4)],
        ];
        assert_eq!(run(&graph, 0)[1], run(&graph, 1)[0]);
    }
}
