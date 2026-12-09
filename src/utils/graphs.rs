use std::collections::{HashMap, HashSet};
use std::marker::PhantomData;


#[derive(Debug, Clone, Hash)]
pub struct Ordered;
#[derive(Debug, Clone, Hash)]
pub struct Unordered;
pub trait GraphVertexOrdering {}
impl GraphVertexOrdering for Ordered {}
impl GraphVertexOrdering for Unordered {}

#[derive(Debug, Clone, Default, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Edge {
    pub src: usize,
    pub dest: usize,
    pub weight: u32,
}

#[derive(Debug, Clone, Default, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Distance {
    pub src: usize,
    pub dest: usize,
    pub distance: u32,
}

#[derive(Debug, Clone, Default, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct WeightedPoint {
    node: usize,
    weight: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Graph<Order: GraphVertexOrdering, T> {
    pub nodes: HashMap<usize, T>,
    pub edges: Vec<Edge>,
    _order: PhantomData<Order>,
}

/// Generalized struct to work with the result of Floyd-Warshall's algorithm.
#[derive(Debug, Clone)]
pub struct FloydWarshall {
    distances: Vec<u32>,
    mod_v: usize,
}

impl FloydWarshall {
    fn index(from: usize, to: usize, mod_v: usize) -> usize {
        from * mod_v + to
    }

    pub fn distance(&self, a: usize, b: usize) -> u32 {
        self.distances[Self::index(a, b, self.mod_v)]
    }
}

impl IntoIterator for FloydWarshall {
    type Item = Distance;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        let distances = &self.distances;
        (0..self.mod_v)
            .flat_map(|i| (0..self.mod_v).map(move |j| {
                Distance {
                    src: i,
                    dest: j,
                    distance: distances[Self::index(i, j, self.mod_v)],
                }
            }))
            .filter(|d| d.distance != u32::MAX)
            .collect::<Vec<_>>()
            .into_iter()
    }
}

impl<T> Graph<Ordered, T> {
    pub fn new_ordered() -> Self {
        Self { nodes: HashMap::new(), edges: vec![], _order: PhantomData }
    }

    pub fn add_edge(&mut self, a: usize, b: usize) {
        self.edges.push(Edge {
            src: a,
            dest: b,
            weight: 1,
        });
    }
}

impl<T> Graph<Unordered, T> {
    pub fn new_unordered() -> Self {
        Self { nodes: HashMap::new(), edges: vec![], _order: PhantomData }
    }

    pub fn add_edge(&mut self, a: usize, b: usize) {
        self.edges.push(Edge {
            src: a,
            dest: b,
            weight: 1,
        });
        self.edges.push(Edge {
            src: b,
            dest: a,
            weight: 1,
        });
    }

    pub fn dijkstra(self: &Graph<Unordered, T>, start_index: usize) -> Vec<u32> {
        let mut q = std::collections::BinaryHeap::new();
        q.push((0, start_index));
        let mut dist = vec![u32::MAX; self.nodes.len()];
        dist[start_index] = 0;
        while let Some((d, node)) = q.pop() {
            println!("({}, {:?})", d, node);
            if d > dist[node] { continue; }

            println!("({}, {:?})", node, self.get_adjacent(node));

            for &edge in &self.get_adjacent(node) {
                let adj = edge.node;
                let w = edge.weight;

                println!("({}, {:?})", adj, dist[adj]);
                if dist[adj] > d + w {
                    dist[adj] = d + w;
                    q.push((d + w, adj));
                }
            }
        }
        dist
    }

    fn get_adjacent(&self, node: usize) -> Vec<WeightedPoint> {
        let starting = self.edges.iter().filter(|e| e.src == node).map(|x| {
            WeightedPoint { node: x.dest, weight: x.weight }
        });
        let ending = self.edges.iter().filter(|e| e.dest == node).map(|x| {
            WeightedPoint { node: x.src, weight: x.weight }
        });
        let set = starting.chain(ending).collect::<HashSet<_>>();
        set.into_iter().collect()
    }

    pub fn floyd_warshall(&self) -> FloydWarshall {
        let mod_v = self.nodes.len();
        let mut result = vec![u32::MAX; mod_v * mod_v];
        for edge in &self.edges() {
            result[FloydWarshall::index(edge.src, edge.dest, mod_v)] = edge.weight;
        }
        for k in 0..mod_v {
            result[FloydWarshall::index(k, k, mod_v)] = 0;
        }

        // Daddy Wikipedia says to put KIJ in this order
        // Mommy graph theory teacher didn't tell us any :(
        for k in 0..mod_v {
            for i in 0..mod_v {
                for j in 0..mod_v {
                    let res_ik = result[FloydWarshall::index(i, k, mod_v)];
                    let res_kj = result[FloydWarshall::index(k, j, mod_v)];
                    let res_ij = result[FloydWarshall::index(i, j, mod_v)];
                    let res_ijk = res_ik.checked_add(res_kj);
                    if let Some(res_ijk) = res_ijk && res_ijk < res_ij {
                        result[FloydWarshall::index(i, j, mod_v)] = res_ijk;
                    }
                }
            }
        }

        FloydWarshall { distances: result, mod_v }
    }
}

impl<Order: GraphVertexOrdering, T> Graph<Order, T> {
    pub fn add_node(&mut self, node: T) {
        self.nodes.insert(self.nodes.len(), node);
    }

    pub fn nodes(&self) -> Vec<(usize, &T)> {
        self.nodes.iter().map(|(k, v)| (*k, v)).collect()
    }

    pub fn edges(&self) -> Vec<Edge> {
        self.edges.clone()
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn get_node_value(&self, node: usize) -> &T {
        &self.nodes[&node]
    }
}