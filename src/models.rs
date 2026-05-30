pub mod graph {
    use slotmap::{SlotMap, new_key_type};
    use std::collections::{HashMap, HashSet};

    new_key_type! {
        pub struct VertexKey;
        pub struct EdgeKey;
    }

    #[derive(Debug, Clone)]
    pub struct Vertex {
        pub original_index: usize,
        pub label: String,
    }

    #[derive(Debug, Clone)]
    pub struct Edge {
        pub source: VertexKey,
        pub target: VertexKey,
    }

    #[derive(Debug, Clone)]
    pub struct Graph {
        pub vertices: SlotMap<VertexKey, Vertex>,
        pub edges: SlotMap<EdgeKey, Edge>,
        pub adjacency: HashMap<VertexKey, Vec<VertexKey>>,
    }

    impl Graph {
        pub fn from_adjacency_matrix_with_labels(
            matrix: Vec<Vec<bool>>,
            directed: bool,
            labels: Option<Vec<String>>,
        ) -> Self {
            let n = matrix.len();
            assert!(n > 0, "Матрица не должна быть пустой");
            assert!(
                matrix.iter().all(|r| r.len() == n),
                "Матрица должна быть квадратной"
            );

            let mut vertices = SlotMap::with_key();
            let mut edges = SlotMap::with_key();
            let mut adjacency = HashMap::with_capacity(n);
            let mut index_to_key = Vec::with_capacity(n);

            for i in 0..n {
                let label = labels
                    .as_ref()
                    .and_then(|l| l.get(i).cloned())
                    .unwrap_or_else(|| i.to_string());

                let key = vertices.insert(Vertex {
                    original_index: i,
                    label,
                });
                index_to_key.push(key);
                adjacency.insert(key, Vec::new());
            }

            for i in 0..n {
                let j_start = if directed { 0 } else { i + 1 };
                for j in j_start..n {
                    if matrix[i][j] {
                        let source = index_to_key[i];
                        let target = index_to_key[j];
                        if source == target {
                            continue;
                        }

                        edges.insert(Edge { source, target });
                        adjacency.get_mut(&source).unwrap().push(target);
                        adjacency.get_mut(&target).unwrap().push(source);
                    }
                }
            }

            Graph {
                vertices,
                edges,
                adjacency,
            }
        }

        pub fn from_adjacency_matrix(matrix: Vec<Vec<bool>>, directed: bool) -> Self {
            Self::from_adjacency_matrix_with_labels(matrix, directed, None)
        }

        pub fn find_components(&self) -> Vec<Vec<VertexKey>> {
            use std::collections::HashSet;

            let mut visited = HashSet::with_capacity(self.vertices.len());
            let mut components = Vec::new();

            for (key, _) in self.vertices.iter() {
                if !visited.contains(&key) {
                    let mut component = Vec::new();
                    self.dfs_visit(key, &mut visited, &mut component);
                    components.push(component);
                }
            }

            components
        }

        fn dfs_visit(
            &self,
            key: VertexKey,
            visited: &mut HashSet<VertexKey>,
            component: &mut Vec<VertexKey>,
        ) {
            if visited.contains(&key) {
                return;
            }

            visited.insert(key);
            component.push(key);

            if let Some(neighbors) = self.adjacency.get(&key) {
                for &neighbor in neighbors {
                    self.dfs_visit(neighbor, visited, component);
                }
            }
        }

        pub fn find_components_iterative(&self) -> Vec<Vec<VertexKey>> {
            use std::collections::{HashSet, VecDeque};

            let mut visited = HashSet::with_capacity(self.vertices.len());
            let mut components = Vec::new();

            for (start_key, _) in self.vertices.iter() {
                if visited.contains(&start_key) {
                    continue;
                }

                let mut component = Vec::new();
                let mut queue = VecDeque::from([start_key]);

                while let Some(key) = queue.pop_front() {
                    if visited.contains(&key) {
                        continue;
                    }

                    visited.insert(key);
                    component.push(key);

                    if let Some(neighbors) = self.adjacency.get(&key) {
                        for &neighbor in neighbors {
                            if !visited.contains(&neighbor) {
                                queue.push_back(neighbor);
                            }
                        }
                    }
                }

                components.push(component);
            }

            components
        }

        pub fn extract_subgraph(
            &self,
            vertex_keys: &[VertexKey],
        ) -> (Self, HashMap<VertexKey, VertexKey>) {
            let vertex_set: std::collections::HashSet<VertexKey> =
                vertex_keys.iter().copied().collect();

            let mut new_vertices = SlotMap::with_key();
            let mut new_edges = SlotMap::with_key();
            let mut new_adjacency = HashMap::with_capacity(vertex_keys.len());
            let mut key_mapping = HashMap::with_capacity(vertex_keys.len());

            for &old_key in vertex_keys {
                if let Some(vertex) = self.vertices.get(old_key) {
                    let new_key = new_vertices.insert(Vertex {
                        original_index: vertex.original_index,
                        label: vertex.label.clone(),
                    });
                    key_mapping.insert(old_key, new_key);
                    new_adjacency.insert(new_key, Vec::new());
                }
            }

            for (_, edge) in self.edges.iter() {
                if vertex_set.contains(&edge.source) && vertex_set.contains(&edge.target) {
                    if let (Some(&new_source), Some(&new_target)) =
                        (key_mapping.get(&edge.source), key_mapping.get(&edge.target))
                    {
                        new_edges.insert(Edge {
                            source: new_source,
                            target: new_target,
                        });
                        new_adjacency.get_mut(&new_source).unwrap().push(new_target);
                        new_adjacency.get_mut(&new_target).unwrap().push(new_source);
                    }
                }
            }

            let new_graph = Graph {
                vertices: new_vertices,
                edges: new_edges,
                adjacency: new_adjacency,
            };

            (new_graph, key_mapping)
        }

        pub fn split_into_components(&self) -> Vec<Self> {
            let components = self.find_components();
            components
                .into_iter()
                .map(|comp| self.extract_subgraph(&comp).0)
                .collect()
        }

        pub fn split_into_components_with_mapping(
            &self,
        ) -> Vec<(Self, HashMap<VertexKey, VertexKey>)> {
            let components = self.find_components();
            components
                .into_iter()
                .map(|comp| self.extract_subgraph(&comp))
                .collect()
        }

        pub fn find_components_original_indices(&self) -> Vec<Vec<usize>> {
            self.find_components()
                .into_iter()
                .map(|comp| {
                    comp.iter()
                        .filter_map(|k| self.vertices.get(*k).map(|v| v.original_index))
                        .collect()
                })
                .collect()
        }
    }
}

pub mod layout {
    use nalgebra::Vector2;
    use slotmap::SecondaryMap;

    #[derive(Clone)]
    pub struct Layout<K: slotmap::Key> {
        pub positions: SecondaryMap<K, Vector2<f32>>,
    }

    impl<K: slotmap::Key> Layout<K> {
        pub fn new() -> Self {
            Self {
                positions: SecondaryMap::new(),
            }
        }

        pub fn insert_random(&mut self, key: K) {
            self.positions.insert(
                key,
                Vector2::new(
                    rand::random::<f32>() * 1000.0,
                    rand::random::<f32>() * 1000.0,
                ),
            );
        }

        pub fn get_pos(&self, key: K) -> Option<&Vector2<f32>> {
            self.positions.get(key)
        }

        pub fn set_pos(&mut self, key: K, pos: Vector2<f32>) {
            self.positions.insert(key, pos);
        }
        pub fn clone_positions_from(
            &mut self,
            other: &Layout<K>,
            key_mapping: &dyn Fn(K) -> Option<K>,
        ) {
            for (old_key, &pos) in other.positions.iter() {
                if let Some(new_key) = key_mapping(old_key) {
                    self.set_pos(new_key, pos);
                }
            }
        }
    }
}

mod forces {
    use nalgebra::Vector2;

    #[inline]
    pub fn repulsive(pos_u: &Vector2<f32>, pos_v: &Vector2<f32>, k: f32) -> Vector2<f32> {
        let diff = pos_u - pos_v;
        let dist = diff.norm().max(0.1);

        let force = (k * k) / (dist * dist);
        force * diff.normalize()
    }

    #[inline]
    pub fn attractive(pos_u: &Vector2<f32>, pos_v: &Vector2<f32>, k: f32) -> Vector2<f32> {
        let diff = pos_v - pos_u;
        let dist = diff.norm().max(0.1);

        let force = (dist / k) - 1.0;
        force * diff.normalize()
    }
}

pub mod fdg {
    use super::forces::{attractive, repulsive};
    use super::graph::{Graph, VertexKey};
    use super::layout::Layout;
    use nalgebra::Vector2;
    use std::collections::HashMap;

    pub struct ForceDirected {
        pub graph: Graph,
        pub layout: Layout<VertexKey>,
        pub k: f32,
        pub cooling_factor: f32,
        pub epsilon: f32,
        pub max_iter: usize,
        pub current_temp: f32,
    }

    impl ForceDirected {
        pub fn new(graph: Graph, _cooling_factor: f32) -> Self {
            let n = graph.vertices.len() as f32;

            let k = if n > 1.0 { (n * 10000.0).sqrt() } else { 50.0 };

            let mut layout = Layout::new();
            for (key, _) in graph.vertices.iter() {
                layout.insert_random(key);
            }

            Self {
                graph,
                layout,
                k,
                cooling_factor: 0.92,
                // cooling_factor: cooling_factor.clamp(0.9, 0.99),
                epsilon: 1.0,
                max_iter: 600,
                current_temp: 0.0,
            }
        }

        pub fn step(&mut self) -> bool {
            let vertices: Vec<VertexKey> = self.graph.vertices.keys().collect();
            if vertices.is_empty() {
                return false;
            }

            if self.current_temp == 0.0 {
                self.current_temp = self.k * 2.0;
            }

            let mut forces: HashMap<VertexKey, Vector2<f32>> =
                vertices.iter().map(|&k| (k, Vector2::zeros())).collect();

            for i in 0..vertices.len() {
                for j in (i + 1)..vertices.len() {
                    let u = vertices[i];
                    let v = vertices[j];
                    let pos_u = self.layout.get_pos(u).copied().unwrap_or_default();
                    let pos_v = self.layout.get_pos(v).copied().unwrap_or_default();

                    let f = repulsive(&pos_u, &pos_v, self.k);
                    *forces.get_mut(&u).unwrap() += f;
                    *forces.get_mut(&v).unwrap() -= f;
                }
            }

            for (_, edge) in self.graph.edges.iter() {
                let pos_u = self
                    .layout
                    .get_pos(edge.source)
                    .copied()
                    .unwrap_or_default();
                let pos_v = self
                    .layout
                    .get_pos(edge.target)
                    .copied()
                    .unwrap_or_default();

                let f = attractive(&pos_u, &pos_v, self.k);
                *forces.get_mut(&edge.source).unwrap() += f;
                *forces.get_mut(&edge.target).unwrap() -= f;
            }

            let mut max_displacement: f32 = 0.0;
            for (&key, &force) in &forces {
                if let Some(pos) = self.layout.get_pos(key).copied() {
                    let displacement = if force.norm() > 0.0 {
                        let len = force.norm().min(self.current_temp);
                        force.normalize() * len
                    } else {
                        Vector2::zeros()
                    };

                    self.layout.set_pos(key, pos + displacement);
                    max_displacement = max_displacement.max(displacement.norm());
                }
            }

            if max_displacement < self.epsilon {
                return false;
            }

            self.current_temp *= self.cooling_factor;

            true
        }

        pub fn run(&mut self) {
            for _ in 0..self.max_iter {
                if !self.step() {
                    break;
                }
            }
        }
    }
}
