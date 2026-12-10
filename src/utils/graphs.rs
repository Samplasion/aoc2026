use std::collections::{HashMap, HashSet};
use std::marker::PhantomData;

/// Marker struct for the directed graph.
#[derive(Debug, Clone, Hash)]
pub struct Directed;
/// Marker struct for the undirected graph.
#[derive(Debug, Clone, Hash)]
pub struct Undirected;
pub trait GraphEdgeDirection {}
impl GraphEdgeDirection for Directed {}
impl GraphEdgeDirection for Undirected {}

/// An edge of the graph.
///
/// An edge connects two nodes, directedly, with a weight (or distance).
#[derive(Debug, Clone, Default, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Edge {
    pub src: usize,
    pub dest: usize,
    pub weight: u32,
}

/// The distance between two nodes.
///
/// This struct represents the distance (or sum of weights) of two possibly non-adjacent
/// nodes. For this reason, this is a different struct than [Edge].
#[derive(Debug, Clone, Default, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Distance {
    pub src: usize,
    pub dest: usize,
    pub distance: u32,
}

/// An index to a node in a graph, and its distance from a starting node.
///
/// This is used as a result of some computations, where the starting node is implied
/// from the context. For this reason, this struct holds no real meaning outside
/// of the contexts in which it appears.
#[derive(Debug, Clone, Default, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DistancedPoint {
    node: usize,
    distance: u32,
}

impl DistancedPoint {
    pub fn node_index(&self) -> usize { self.node }
    pub fn distance(&self) -> u32 { self.distance }
}

/// A graph.
///
/// A graph is a collection of nodes with edges connecting them.
/// The edges may be directed (`A->B`) or undirected (`A-B`). The
/// [Directed] and [Undirected] markers may be used to specify
/// which graph is being constructed. Depending on the
/// direction, some methods are not available, and others
/// may have different behaviors.
#[derive(Debug, Clone, Default)]
pub struct Graph<Order: GraphEdgeDirection, T> {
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

    /// A utility function to find the distance between two vertices, as a
    /// result of running Floyd-Warshall's algorithm on a graph.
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

impl<T> Graph<Directed, T> {
    /// Creates a new directed graph.
    pub fn new_directed() -> Self {
        Self { nodes: HashMap::new(), edges: vec![], _order: PhantomData }
    }

    /// Create an edge between two nodes.
    ///
    /// As a directed graph, this function only connects A to B, and not vice versa.
    pub fn add_edge(&mut self, a: usize, b: usize) {
        self.edges.push(Edge {
            src: a,
            dest: b,
            weight: 1,
        });
    }
}

impl<T> Graph<Undirected, T> {
    /// Creates a new undirected graph.
    pub fn new_undirected() -> Self {
        Self { nodes: HashMap::new(), edges: vec![], _order: PhantomData }
    }

    /// Create an edge between two nodes.
    ///
    /// As an undirected graph, this function connects A to B, and B to A.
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

    /// Compute a vector of distances from the given node to any node.
    ///
    /// This function uses Dijkstra's algorithm to
    /// return a vector of minimum distances from the given node to any
    /// other node. If you're looking for all distances from all nodes,
    /// consider using [floyd_warshall] instead.
    pub fn dijkstra(self: &Graph<Undirected, T>, start_index: usize) -> Vec<u32> {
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
                let w = edge.distance;

                println!("({}, {:?})", adj, dist[adj]);
                if dist[adj] > d + w {
                    dist[adj] = d + w;
                    q.push((d + w, adj));
                }
            }
        }
        dist
    }

    /// Returns a vector containing the adjacent nodes, and their distance, to the given node.
    pub fn get_adjacent(&self, node: usize) -> Vec<DistancedPoint> {
        let starting = self.edges.iter().filter(|e| e.src == node).map(|x| {
            DistancedPoint { node: x.dest, distance: x.weight }
        });
        let ending = self.edges.iter().filter(|e| e.dest == node).map(|x| {
            DistancedPoint { node: x.src, distance: x.weight }
        });
        let set = starting.chain(ending).collect::<HashSet<_>>();
        set.into_iter().collect()
    }

    /// Compute a matrix of distances from any node to any node.
    ///
    /// This function uses Floyd and Warshall's algorithm to
    /// return a [FloydWarshall] matrix of minimum distances
    /// from any starting point to any ending point. If you're
    /// looking for all distances from a specific node,
    /// consider using [dijkstra] instead.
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

impl<Order: GraphEdgeDirection, T> Graph<Order, T> {
    /// Add a node to the graph.
    pub fn add_node(&mut self, node: T) {
        self.nodes.insert(self.nodes.len(), node);
    }

    /// Returns the nodes of the graph.
    pub fn nodes(&self) -> Vec<(usize, &T)> {
        self.nodes.iter().map(|(k, v)| (*k, v)).collect()
    }

    /// Returns the edges of the graph.
    pub fn edges(&self) -> Vec<Edge> {
        self.edges.clone()
    }

    /// Returns the number of nodes in the graph.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Returns the value of the node with the given index.
    pub fn get_node_value(&self, node: usize) -> &T {
        &self.nodes[&node]
    }

    /// Returns the first node with a value equal to [value].
    ///
    /// If multiple nodes share the same value, then this function
    /// may return the first, the last, or any of the nodes. It is
    /// thus a logical error to call this function on non-uniquely
    /// valued nodes.
    pub fn get_node_index(&self, value: &T) -> Option<usize>
      where T: PartialEq {
        self.nodes.iter().find_map(|(p, v)| if *v == *value { Some(*p) } else { None })
    }
}