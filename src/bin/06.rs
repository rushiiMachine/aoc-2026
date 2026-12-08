use arrayvec::ArrayVec;
use bitvec::vec::BitVec;
use nalgebra::{Matrix3, Matrix3x2, Point2};
use std::cmp::max;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};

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

/// Parses the undirected graph input into a directed adjacency list.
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

/// Traverses the adjacency list to reconstruct an inverse grid mapping (bulb -> coordinates)
fn reconstruct_grid(adj: &GraphAdjList) -> HashMap::<BulbId, (usize, usize)> {
    // Map bulbs to a coordinate point
    let mut grid_inv = HashMap::<BulbId, (usize, usize)>::with_capacity(adj.len());

    // Corner vertices only have 2 edges; find any corner to use as an origin
    let corner = adj.iter()
        .filter(|&(_, neighbors)| neighbors.len() == 2)
        .map(|(&id, _)| id)
        .next().unwrap();

    // Write origin corner to the grid
    grid_inv.insert(corner, (0, 0));

    // Traverse the sides of the graph orthogonal to the origin, adding its nodes to the grid
    fn traverse_side(neighbor: BulbId,
                     axis: Axis,
                     offset: usize,
                     adj: &GraphAdjList,
                     grid_inv: &mut HashMap<BulbId, (usize, usize)>,
    ) {
        // Add neighbor to grid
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

                traverse_side(neighbor_next, axis, offset + 1, adj, grid_inv);
            }
        }
    }
    assert_eq!(adj[&corner].len(), 2);
    traverse_side(adj[&corner][0], Axis::X, 1, &adj, &mut grid_inv);
    traverse_side(adj[&corner][1], Axis::Y, 1, &adj, &mut grid_inv);

    // Run BFS from already-visited node (1,0) to start
    // scanning the rest of the unvisited graph starting at (1,1) to (1+n, 1+n)
    // "visited" equates to having a populated entry in grid_inv
    let bfs_start = grid_inv.iter()
        .filter(|&(_, &coord)| coord == (1, 0))
        .map(|(&id, _)| id)
        .next().unwrap();
    let mut found = VecDeque::<BulbId>::from_iter([bfs_start]);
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
            grid_inv.insert(neighbor, coord);
        }
    }

    grid_inv
}

/// Calculates grid mapping parameters (reflection, translation, rotation)
/// from 3 input points (before + after mapping), and applies the same
/// transformation to a 4th point to find it's mapped position.
///
/// Each point transformation ((x,y) -> (x',y') can be modeled with these equations:  \
/// `x' = (x - p) * m_x * cos(θ) - (y - p) * m_y * sin(θ) + p + ∆x`                   \
/// `y' = (x - p) * m_x * sin(θ) + (y - p) * m_y * cos(θ) + p + ∆y`
///
/// Where the following variables mean:
/// - `x`: The original point's x coordinate (known)
/// - `y`: The original point's y coordinate (known)
/// - `x'`: The mapped point's new x coordinate (known)
/// - `y'`: The mapped point's new y coordinate (known)
/// - `p`: The center point `(p,p)` of the square grid (known)
/// - `m_x`: A horizontal reflection factor; -1 if flipped, 1 if not. (unknown)
/// - `m_y`: A vertical reflection factor; -1 if flipped, 1 if not. (unknown)
/// - `θ`: The rotation angle around the center point ("contained" within the first quadrant).
///        However, we will treat `cos(θ)` and `sin(θ)` separately and solve for them both.
/// - `∆x`: The horizontal translation factor.
/// - `∆y`: The vertical translation factor.
///
/// However, we will first linearize the above equations to make them
/// possible to solve with a bit of linear algebra (and omit having to actually
/// deal with the above variables mostly, only using our combined factors below):
///
/// Expanding and rearranging both equations we get: \
/// `x' = x * (m_x * cos(θ)) - y * (m_y * sin(θ)) + (-p * m_x * cos(θ) + p * m_y * sin(θ) + p + ∆x)` \
/// `y' = x * (m_x * sin(θ)) - y * (m_y * cos(θ)) + (-p * m_x * sin(θ) + p * m_y * cos(θ) + p + ∆y)`
///
/// The unknowns are enclosed in parentheses for clarity. Note that means we can substitute them
/// for abstracted variables and solve for them instead. Let us define substitutions: \
/// - `a = m_x * cos(θ)`
/// - `b = -m_y * sin(θ)`
/// - `c = -p * m_x * sin(θ) + p * m_y * cos(θ) + p + ∆y`
///
/// - `d = m_x * sin(θ)`
/// - `e = m_y * cos(θ)`
/// - `f = -p * m_x * sin(θ) + p * m_y * cos(θ) + p + ∆y`
///
/// Now we can rewrite the previous expanded equations as such: \
/// - `x' = x * a  +  y * b  +  c`
/// - `y' = x * d  +  y * e  +  f`
///
/// Since we have 3 points, we have a system of 6 equations, such that we can solve for
/// a, b, c, d, e, f to use later with a few matrix operations:
/// ```
/// [ x_1, y_1, 1 ]     [ a, d ]     [ x'_1, y'_1 ]
/// [ x_2, y_2, 1 ]  ⋅  [ b, e ]  =  [ x'_2, y'_2 ]
/// [ x_3, y_3, 1 ]     [ c, f ]     [ x'_3, y'_3 ]
///   (sources)         (factors)    (destinations)
/// ```
/// We can rearrange to solve for factors:
/// ```
/// [ a, d ]     [ x_1, y_1, 1 ] ^(-1)    [ x'_1, y'_1 ]
/// [ b, e ]  =  [ x_2, y_2, 1 ]     ⋅    [ x'_2, y'_2 ]
/// [ c, f ]     [ x_3, y_3, 1 ]          [ x'_3, y'_3 ]
/// (factors)       (sources)             (destinations)
/// ```
/// Once we have solved for the factors, we can skip solving for the
/// individual components that make up the factors, and instead apply the
/// substituted formula on our new point to get its transformed location:
/// - `x_4' = x_4 * a  +  y_4 * b  +  c`
/// - `y_4' = x_4 * d  +  y_4 * e  +  f`
///
/// At this point, we've gotten the point but here's some additional information
/// as to how to solve for the variables we initially defined for our original
/// transformation formula;
///
/// We cannot directly solve for m_x and m_y, because they end up being
/// squared on both sides to get rid of the trig functions, making solving
/// for the sign of either impossible. Thus, we can apply a determinant on the matrix
/// ```
/// [ a, b ]
/// [ d, e ]  =>  determinant(...) = a*e - b*d
///                                = m_x * cos(θ) * m_y * cos(θ) + m_y * sin(θ) * m_x * sin(θ)
///                                = m_x * m_y * (sin(θ)^2 + cos(θ))
///                                = m_x * m_y
/// ```
/// Thus, if `a*e - b*d = m_x * m_y < 0` then either m_x or m_y is negative,
/// meaning there is a flip of some kind. Note that it does not matter which one,
/// since we can flip + do a rotation to achieve the same thing.
///
/// Thus, if the determinant is negative, we can either set
/// (m_x = -1, m_y = 1) or (m_x = 1, m_y = -1).
///
/// From here, we can just rearrange the other equations to solve for cos(θ), sin(θ), and θ:    \
/// - `cos(θ) = a / m_x`
/// - `sin(θ) = -b / m_y`
/// - `θ = arccos(a / m_x)`
///
/// And lastly, to solve for ∆x and ∆y, we can just solve for both of them
/// by rearranging the equations equaling to `c` and `f` respectively.
///
/// Once we have solved for everything we can apply the very first formula we wrote
/// on the 4th point to achieve the same result as we had already gotten.
fn calculate_point(p1: Point2<f32>, p1p: Point2<f32>,
                   p2: Point2<f32>, p2p: Point2<f32>,
                   p3: Point2<f32>, p3p: Point2<f32>,
                   p4: Point2<f32>,
) -> Point2<f32> {
    let sources = Matrix3::new(
        p1.x, p1.y, 1.0,
        p2.x, p2.y, 1.0,
        p3.x, p3.y, 1.0,
    );
    let destinations = Matrix3x2::new(
        p1p.x, p1p.y,
        p2p.x, p2p.y,
        p3p.x, p3p.y,
    );

    // Matrix multiply sources^(-1) * destinations to get params
    let params = sources.try_inverse().unwrap() * destinations;

    // Destructure params in column-major order
    let [[a, b, c], [d, e, f]] = params.data.0;

    // Apply mapping parameters to the 4th point
    Point2::new(
        p4.x * a + p4.y * b + c,
        p4.x * d + p4.y * e + f,
    )
}

pub fn part_two(input: &str) -> Option<String> {
    let adj = parse_adj_list(input);
    let grid_inv = reconstruct_grid(&adj);

    // The example requires different parameters and mapping than real input
    #[cfg(test)]
    let new_point = calculate_point(
        t2p(grid_inv[&1]), t2p((11, 20)), // Bulb (id=1) should be at (11, 20)
        t2p(grid_inv[&2]), t2p((10, 22)), // Bulb (id=2) should be at (10, 22)
        t2p(grid_inv[&3]), t2p((12, 20)), // Bulb (id=3) should be at (12, 20)
        t2p(grid_inv[&7]), // Find coordinate for bulb (id=7)
    );

    #[cfg(not(test))]
    let new_point = calculate_point(
        t2p(grid_inv[&1]), t2p((47, 30)), // Bulb (id=1) should be at (47,30)
        t2p(grid_inv[&2]), t2p((29, 59)), // Bulb (id=2) should be at (29,59)
        t2p(grid_inv[&3]), t2p((56, 35)), // Bulb (id=3) should be at (56,35)
        t2p(grid_inv[&2026]), // Find coordinate for bulb (id=2026)
    );

    Some(format!("{},{}", new_point.x, new_point.y))
}

/// Convert coordinate tuple to Point2 for linear algebra
#[inline]
fn t2p(coord: (usize, usize)) -> Point2<f32> {
    Point2::new(coord.0 as f32, coord.1 as f32)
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
