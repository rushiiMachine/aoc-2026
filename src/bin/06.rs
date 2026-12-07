use array2d::Array2D;
use arrayvec::ArrayVec;
use bitvec::vec::BitVec;
use std::cmp::max;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use nalgebra::{Matrix, Matrix2x3, Matrix3, Matrix3x2, Point, Point2};

advent_of_code::solution!(6);

#[derive(Debug, Clone, Copy)]
enum Axis { X, Y }

impl Axis {
    fn scaled(&self, scale: usize) -> (usize, usize) {
        match self {
            Axis::X => (1 * scale, 0),
            Axis::Y => (0, 1 * scale),
        }
    }
}

type BulbId = usize;
type GraphAdjList = HashMap<BulbId, ArrayVec<BulbId, 4>>;

// Parses the undirected graph input into a directed adjacency list & maximum bulb id seen.
fn parse_adj_list(input: &str) -> GraphAdjList {
    let mut adj = GraphAdjList::new();

    for line in input.lines() {
        let mut tokens = line.split(&['-', ',']);
        let start = tokens.next().unwrap()
            .parse::<BulbId>().unwrap();

        let ends = tokens
            .map(|tok| tok.parse::<BulbId>().unwrap())
            .collect::<ArrayVec<BulbId, 4>>();

        // Add reverse edges since graph is undirected
        for &end in &ends {
            adj.entry(end)
                .and_modify(|edges| edges.push(start))
                .or_insert_with(|| ArrayVec::from_iter([start]));
        }

        match adj.entry(start) {
            Entry::Occupied(mut edges) =>
                { edges.get_mut().extend(ends); }
            Entry::Vacant(edges) =>
                { edges.insert(ends); },
        }
    }
    adj
}

pub fn part_one(input: &str) -> Option<u64> {
    let adj = parse_adj_list(input);
    // Light Bulb IDs are not sequential; there are fewer nodes than the max id.
    let max_id = *adj.keys().max().unwrap();

    // Corner vertices only have 2 edges; find their ids
    let corners = adj.iter()
        .filter(|&(_, neighbors)| neighbors.len() == 2)
        .map(|(&id, _)| id)
        .collect::<ArrayVec<_, 4>>();

    // Modified BFS to run from all 4 corners at once to find center
    let mut found = VecDeque::from_iter(corners.iter().copied());
    let mut visited = BitVec::<usize>::repeat(false, max_id);
    for &id in &corners {
        // Mark corners as visited first
        visited.set(id - 1, true);
    }
    while let Some(id) = found.pop_front() {
        // Last node visited should be the center
        if found.is_empty() {
            return Some(id as u64);
        }

        for &neighbor in &adj[&id] {
            // Ensure neighbor is not already visited
            if !visited.replace(neighbor - 1, true) {
                found.push_back(neighbor);
            }
        }
    }

    None
}

// Traverses the adjacency list to reconstruct an inverse grid mapping (bulb -> coordinates)
fn reconstruct_grid(adj: &GraphAdjList) -> HashMap::<BulbId, (usize, usize)> {
    // Light Bulb IDs are not sequential; there are fewer nodes than the max id.
    let max_id = *adj.keys().max().unwrap();

    // Map the coordinate grid to a bulb, and a bulb to a coordinate
    let grid_side_len = adj.len().isqrt(); // Always a perfect square
    let mut grid = Array2D::<Option<BulbId>>::filled_with(None, grid_side_len, grid_side_len);
    let mut grid_inv = HashMap::<BulbId, (usize, usize)>::with_capacity(adj.len());

    // Corner vertices only have 2 edges; find any corner to use as an origin
    let corner = adj.iter()
        .filter(|&(_, neighbors)| neighbors.len() == 2)
        .map(|(&id, _)| id)
        .next().unwrap();

    // Write origin corner to the grid
    grid[(0, 0)] = Some(corner);
    grid_inv.insert(corner, (0, 0));

    // Traverse the sides of the graph orthogonal to the origin, adding its nodes to the grid
    fn traverse_side(neighbor: BulbId,
                     axis: Axis,
                     offset: usize,
                     adj: &GraphAdjList,
                     grid: &mut Array2D::<Option<BulbId>>,
                     grid_inv: &mut HashMap<BulbId, (usize, usize)>,
    ) {
        // Add neighbor to grid
        grid[axis.scaled(offset)] = Some(neighbor);
        grid_inv.insert(neighbor, axis.scaled(offset));

        // Continue searching when this is a side node
        let neighbor_degree = adj[&neighbor].len();
        if neighbor_degree == 3 {
            for &neighbor_next in &adj[&neighbor] {
                // Don't recurse backwards; ignore visited neighbors
                if grid_inv.contains_key(&neighbor_next) {
                    continue;
                }

                // Filter for only corner & side nodes
                let neighbor_next_degree = adj[&neighbor_next].len();
                if neighbor_next_degree == 4 {
                    continue;
                }

                traverse_side(neighbor_next, axis, offset + 1, adj, grid, grid_inv);
            }
        }
    }
    assert_eq!(adj[&corner].len(), 2);
    traverse_side(adj[&corner][0], Axis::X, 1, &adj, &mut grid, &mut grid_inv);
    traverse_side(adj[&corner][1], Axis::Y, 1, &adj, &mut grid, &mut grid_inv);

    // Run BFS from already-visited node (1,0) to start
    // scanning the rest of the unvisited graph starting at (1,1) to (1+n, 1+n)
    // "visited" equates to having a populated entry in grid_inv
    let mut found = VecDeque::<BulbId>::from_iter([grid[(1, 0)].unwrap()]);
    while let Some(curr) = found.pop_front() {
        for &neighbor in &adj[&curr] {
            // Ensure neighbor is not already visited
            if grid_inv.contains_key(&neighbor) {
                continue;
            }
            found.push_back(neighbor);

            // Populate this node's coordinates based on two of
            // its already visited neighbors in the direction of the origin
            let mut back_refs = adj[&neighbor].iter().copied()
                .filter(|id| grid_inv.contains_key(id));

            // We already know the coordinates of two direct neighbors
            let rear_a_coord = grid_inv[&back_refs.next().unwrap()];
            let rear_b_coord = grid_inv[&back_refs.next().unwrap()];

            let coord = (
                max(rear_a_coord.0, rear_b_coord.0),
                max(rear_a_coord.1, rear_b_coord.1)
            );
            grid[coord] = Some(neighbor);
            grid_inv.insert(neighbor, coord);
        }
    }

    grid_inv
}

// Calculates grid mapping parameters (reflection, translation, rotation)
// from 3 input points (before + after mapping), and applies the same mapping
// to a 4th point to find it's mapped position.
fn calculate_point(p1: Point2<usize>, p1p: Point2<usize>,
                   p2: Point2<usize>, p2p: Point2<usize>,
                   p3: Point2<usize>, p3p: Point2<usize>,
                   p4: Point2<usize>,
                   grid_center: Point2<usize>,
) -> Point2<usize> {
    // Ensure we have square grid
    assert_eq!(grid_center.x, grid_center.y);
    let center = grid_center.x as f32;

    let sources = Matrix3::new(
        p1.x as f32, p1.y as f32, 1.0,
        p2.x as f32, p2.y as f32, 1.0,
        p3.x as f32, p3.y as f32, 1.0,
    );
    let destinations = Matrix3x2::new(
        p1p.x as f32, p1p.y as f32,
        p2p.x as f32, p2p.y as f32,
        p3p.x as f32, p3p.y as f32,
    );

    // Matrix multiply sources^(-1) * destinations to get params
    let params = sources.try_inverse().unwrap() * destinations;

    // Destructure params in column-major order
    let [[a, b, c], [d, e, f]] = params.data.0;

    // Determine if there was a horizontal *or* vertical flip
    let flip_determinant = a*e - b*d;
    let flip_vertical = flip_determinant < 0.0;
    let flip_horizontal = !flip_vertical;

    // Figure out the rotation angle in degrees around the center point
    let cos_angle = a / (flip_horizontal as i32 as f32);
    let sin_angle = -b / (flip_vertical as i32 as f32);

    // Figure out the global translation offset for the points
    let translation_x = center * (a + b - 1.0) + c;
    let translation_y = center * (d + e - 1.0) + f;

    // Apply mapping parameters to the 4th point
    let p4p_x = (p4.x as f32) * a + (p4.y as f32) * b + c;
    let p4p_y = (p4.x as f32) * d + (p4.y as f32) * e + f;
    Point2::new(p4p_x as usize, p4p_y as usize)
}

pub fn part_two(input: &str) -> Option<String> {
    let adj = parse_adj_list(input);
    let grid_inv = reconstruct_grid(&adj);
    let grid_side_len = adj.len().isqrt();

    // let new_point = calculate_point(
    //     t2p(grid_inv[&1]), t2p((11, 20)),
    //     t2p(grid_inv[&2]), t2p((10, 22)),
    //     t2p(grid_inv[&3]), t2p((12, 20)),
    //     t2p(grid_inv[&7]),
    //     t2p((grid_side_len, grid_side_len))
    // );
    let new_point = calculate_point(
        t2p(grid_inv[&1]), t2p((47, 30)),
        t2p(grid_inv[&2]), t2p((29, 59)),
        t2p(grid_inv[&3]), t2p((56, 35)),
        t2p(grid_inv[&2026]),
        t2p((grid_side_len, grid_side_len))
    );

    Some(format!("{},{}", new_point.x, new_point.y))
}

// Convert coordinate tuple to Point2
fn t2p(c: (usize, usize)) -> Point2<usize> {
    Point2::new(c.0, c.1)
}

#[allow(dead_code)]
fn print_grid(grid: &Array2D<Option<BulbId>>) {
    for row in grid.rows_iter() {
        for id in row {
            match id {
                None => print!(".    "),
                Some(id) => print!("{id:<4} "),
            }
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("12,22".to_string()));
    }
}
