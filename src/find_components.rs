pub fn find_components(matrix: Vec<Vec<bool>>) -> Vec<Vec<usize>> {
    let graph = matrix_to_list(matrix);

    let graph_len = graph.len();
    let mut components: Vec<Vec<usize>> = vec![];
    let mut visited: Vec<bool> = vec![false; graph_len];

    for v in 0..graph_len {
        if !visited[v] {
            let mut component = vec![];
            dfs(&graph, &mut visited, v, &mut component);
            components.push(component);
        }
    }
    components
}

fn matrix_to_list(matrix: Vec<Vec<bool>>) -> Vec<Vec<usize>> {
    let matrix_len = matrix.len();
    let mut list: Vec<Vec<usize>> = vec![];

    for i in 0..matrix_len {
        for j in 0..matrix_len {
            if matrix[i][j] == true {
                list[i].push(j);
            }
        }
    }

    list
}

fn dfs(graph: &[Vec<usize>], visited: &mut [bool], vertice: usize, component: &mut Vec<usize>) {
    visited[vertice] = true;
    component.push(vertice);

    for v in &graph[vertice] {
        if !visited[*v] {
            dfs(graph, visited, *v, component);
        }
    }
}
