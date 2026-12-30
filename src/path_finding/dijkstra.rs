use std::collections::BinaryHeap;
use std::cmp::Reverse;

pub fn run(adj: &[Vec<(usize, i64)>], source: usize) -> Vec<i64> {
    let mut dist: Vec<i64> = vec![i64::MAX; adj.len()];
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
