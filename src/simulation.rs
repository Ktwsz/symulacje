use rand::seq::SliceRandom;

use crate::common::{Cell, Distress, Grid};

type Direction = (isize, isize);

#[derive(Copy, Clone)]
pub struct Agent {
    pub id: usize,

    pub x: usize,
    pub y: usize,
    evacuated: bool,
    last_move: Option<Direction>,

    distress: Option<Distress>,
}

pub struct SimulationGrid {
    width: usize,
    height: usize,

    grid: Grid,
    distance_map: Vec<Vec<u32>>,
    agents_count: usize,
    pub agents: Vec<Agent>,
    distressed_agents: usize,

    params: Params,

    pub congestion: Vec<Vec<f64>>,
}

pub struct SimulationResult {
    pub time: usize,
    pub evacuated_agents: usize,
    pub immobilized_agents: usize,
    pub steps: SimulationSteps,
}

struct Params {
    distance_weight: f64,
    repulsion_weight: f64,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            distance_weight: 1.0,
            repulsion_weight: 1.0,
        }
    }
}

pub type SimulationSteps = Vec<(usize, usize, usize, usize, Cell)>;

impl SimulationGrid {
    pub fn from_grid(grid: &Grid, agents_count: usize) -> Self {
        let mut simulation_grid = grid.clone();
        let mut empty_cells = get_empty_cells(&simulation_grid);

        empty_cells.shuffle(&mut rand::rng());

        let agents: Vec<Agent> = empty_cells
            .into_iter()
            .take(agents_count)
            .enumerate()
            .map(|(i, (x, y))| Agent::new(i, x, y))
            .collect();

        for agent in &agents {
            simulation_grid[agent.x][agent.y] = Cell::Agent(None);
        }

        Self {
            width: grid.len(),
            height: grid.first().unwrap().len(),
            grid: simulation_grid,
            distance_map: calculate_distance_map(grid),
            agents_count,
            agents,
            distressed_agents: f64::floor(agents_count as f64 * 0.1) as usize,
            params: Default::default(),
            congestion: vec![vec![0.0; grid.first().unwrap().len()]; grid.len()],
        }
    }

    pub fn run(&mut self, max_iters: usize) -> SimulationResult {
        let mut steps = self
            .agents
            .iter()
            .cloned()
            .map(|agent| (0, agent.id, agent.x, agent.y, Cell::Agent(None)))
            .collect::<Vec<_>>();

        for i in 1..=max_iters {
            let moves = self.step();
            steps.extend(moves.into_iter().map(move |(id, x, y, c)| (i, id, x, y, c)));

            for &agent in &self.agents {
                self.congestion[agent.x][agent.y] += 1.0;
            }

            if self
                .agents
                .iter()
                .all(|a| a.distress == Some(Distress::Accident))
            {
                self.divide_congestion_by_total_iters(i);
                return SimulationResult {
                    time: i,
                    evacuated_agents: self.agents_count - self.agents.len(),
                    immobilized_agents: self.agents.len(),
                    steps,
                };
            }
        }

        self.divide_congestion_by_total_iters(max_iters);

        SimulationResult {
            time: max_iters,
            evacuated_agents: self.agents_count - self.agents.len(),
            immobilized_agents: self.agents.len(),
            steps,
        }
    }

    fn step(&mut self) -> Vec<(usize, usize, usize, Cell)> {
        let mut moves = Vec::new();

        for i in 0..self.agents.len() {
            if let Some((nx, ny, dir)) = self.choose_move(i) {
                // println!("move chosen: {:?}", (nx, ny));
                // println!("-------");
                let agent = &mut self.agents[i];

                self.grid[agent.x][agent.y] = Cell::Empty;
                agent.x = nx;
                agent.y = ny;
                moves.push((agent.id, nx, ny, agent.to_cell()));

                if self.grid[nx][ny] == Cell::Exit {
                    agent.evacuated = true;
                    continue;
                }

                self.grid[agent.x][agent.y] = agent.to_cell();
                agent.last_move = Some(dir);
            }
        }

        self.agents.retain(Agent::not_evacuated);

        self.assign_distress(&mut moves);

        moves
    }

    fn choose_move(&mut self, agent_id: usize) -> Option<(usize, usize, Direction)> {
        let mut values = Vec::new();
        let mut moves = Vec::new();

        let mut d_min = f64::MAX;
        let mut d_max = f64::MIN;

        let mut r_min = f64::MAX;
        let mut r_max = f64::MIN;

        // println!("-------");
        // println!("agent {}", self.id);
        for (nx, ny, dir) in self.neighbourhood(self.agents[agent_id].x, self.agents[agent_id].y) {
            match self.grid[nx][ny] {
                Cell::Empty | Cell::Exit => {
                    let i = self.agents[agent_id].inertia(dir);

                    let d = self.distance_map[nx][ny] as f64;

                    let r = self.repulsion(nx, ny);

                    d_min = f64::min(d_min, d);
                    d_max = f64::max(d_max, d);

                    r_min = f64::min(r_min, r);
                    r_max = f64::max(r_max, r);

                    values.push((d, r, i));
                    moves.push(((nx, ny, dir), 0.0));
                }
                _ => {}
            }
        }

        for (ix, (d, r, i)) in values.iter().enumerate() {
            let d = if d_max != d_min {
                (d_max - d) / (d_max - d_min)
            } else {
                1.0
            };
            // println!("r: {} | r_min: {} | r_max: {}", r, r_min, r_max);
            let r = if r_max != r_min {
                (r_max - r) / (r_max - r_min)
            } else {
                1.0
            };
            let p = i * (self.params.distance_weight * d + self.params.repulsion_weight * r);

            // println!(
            //     "move: {:?} | distance: {} | respulsion: {} | p: {}",
            //     moves[i].0, d, r, p
            // );
            moves[ix].1 = p;
        }

        self.agents[agent_id].choose_move(moves)
    }

    fn assign_distress(&mut self, moves: &mut Vec<(usize, usize, usize, Cell)>) {
        let current_distressed = self.agents.iter().filter(|&a| a.distress.is_some()).count();
        if current_distressed >= self.distressed_agents {
            return;
        }

        let mut agents: Vec<&mut Agent> = self
            .agents
            .iter_mut()
            .filter(|a| a.distress.is_none())
            .collect();

        use rand::prelude::*;
        let mut rng = rand::rng();
        agents.shuffle(&mut rng);

        for agent in agents
            .iter_mut()
            .take(self.distressed_agents - current_distressed)
        {
            let pick = rng.random::<f64>();

            agent.distress = Some(if pick <= 0.33 {
                Distress::Accident
            } else if pick <= 0.66 {
                Distress::Hysteria(100)
            } else {
                Distress::Disorientation(100)
            });

            moves.push((agent.id, agent.x, agent.y, agent.to_cell()));
        }
    }

    fn divide_congestion_by_total_iters(&mut self, max_iter: usize) {
        for row in &mut self.congestion {
            for cell in row {
                *cell /= max_iter as f64;
            }
        }
    }

    fn neighbourhood(&self, x: usize, y: usize) -> impl Iterator<Item = (usize, usize, Direction)> {
        vec![(0, -1), (0, 1), (-1, 0), (1, 0)]
            .into_iter()
            .filter_map(move |(dx, dy)| {
                let nx = x as isize + dx;
                let ny = y as isize + dy;

                if nx >= 0 && nx < self.width as isize && ny >= 0 && ny < self.height as isize {
                    Some((nx as usize, ny as usize, (dx, dy)))
                } else {
                    None
                }
            })
    }

    fn repulsion(&self, x: usize, y: usize) -> f64 {
        self.neighbourhood(x, y)
            .map(|(nx, ny, _)| match self.grid[nx][ny] {
                Cell::Wall | Cell::Agent(_) => {
                    if nx == x || ny == y {
                        1.0
                    } else {
                        f64::sqrt(2.0) / 2.0
                    }
                }
                _ => 0.0,
            })
            .sum()
    }
}

impl Agent {
    fn choose_move(
        &mut self,
        moves: Vec<((usize, usize, Direction), f64)>,
    ) -> Option<(usize, usize, Direction)> {
        if let Some(_) = self.distress {
            return self.choose_move_distress(moves);
        }

        if moves.is_empty() {
            return None;
        }

        if moves.len() == 1 {
            return Some(moves[0].0);
        }

        choose_random(moves)
    }

    fn choose_move_distress(
        &mut self,
        mut moves: Vec<((usize, usize, Direction), f64)>,
    ) -> Option<(usize, usize, Direction)> {
        match self.distress.unwrap() {
            Distress::Accident => None,
            Distress::Hysteria(iters) => {
                self.distress = if iters == 0 {
                    None
                } else {
                    Some(Distress::Hysteria(iters - 1))
                };
                None
            }
            Distress::Disorientation(iters) => {
                self.distress = if iters == 0 {
                    None
                } else {
                    Some(Distress::Disorientation(iters - 1))
                };
                for m in moves.iter_mut() {
                    m.1 = 1.0;
                }
                choose_random(moves)
            }
        }
    }

    fn inertia(&self, dir: (isize, isize)) -> f64 {
        match self.last_move {
            Some(prev) if prev == dir => 1.2,
            _ => 1.0,
        }
    }

    fn not_evacuated(&self) -> bool {
        !self.evacuated
    }

    fn to_cell(&self) -> Cell {
        Cell::Agent(self.distress)
    }

    fn new(id: usize, x: usize, y: usize) -> Self {
        Self {
            id,
            x,
            y,
            evacuated: false,
            last_move: None,
            distress: None,
        }
    }
}

fn get_empty_cells(grid: &Grid) -> Vec<(usize, usize)> {
    grid.iter()
        .enumerate()
        .map(|(i, row)| row.iter().enumerate().map(move |(j, cell)| (i, j, cell)))
        .flatten()
        .filter_map(|(x, y, cell)| {
            if *cell == Cell::Empty {
                Some((x, y))
            } else {
                None
            }
        })
        .collect()
}

fn calculate_distance_map(grid: &Grid) -> Vec<Vec<u32>> {
    let mut distances = vec![vec![u32::MAX; grid.first().unwrap().len()]; grid.len()];
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] == Cell::Exit {
                distances[i][j] = 0;
            }
        }
    }

    let filter = [(-1, -1, 2), (-1, 0, 1), (-1, 1, 2), (0, -1, 1)];

    for x in 0..grid.len() {
        for y in 0..grid[x].len() {
            for (dx, dy, step) in filter {
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                if nx < 0 || nx >= grid.len() as isize || ny < 0 || ny >= grid[y].len() as isize {
                    continue;
                }
                if distances[nx as usize][ny as usize] == u32::MAX {
                    continue;
                }

                distances[x][y] =
                    u32::min(distances[x][y], distances[nx as usize][ny as usize] + step);
            }
        }
    }

    let filter = [(1, 1, 2), (1, 0, 1), (1, -1, 2), (0, 1, 1)];

    for x in (0..grid.len()).rev() {
        for y in (0..grid[x].len()).rev() {
            for (dx, dy, step) in filter {
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                if nx < 0 || nx >= grid.len() as isize || ny < 0 || ny >= grid[y].len() as isize {
                    continue;
                }
                if distances[nx as usize][ny as usize] == u32::MAX {
                    continue;
                }

                distances[x][y] =
                    u32::min(distances[x][y], distances[nx as usize][ny as usize] + step);
            }
        }
    }

    distances
}

fn choose_random<T>(moves: Vec<(T, f64)>) -> Option<T> {
    use rand::prelude::*;
    let total: f64 = moves.iter().map(|(_, w)| w).sum();
    let mut rng = rand::rng();
    let pick = rng.random::<f64>() * total;

    let mut cumulative = 0.0;

    for (next_move, weight) in moves {
        cumulative += weight;
        if pick < cumulative {
            return Some(next_move);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calulate_distance() {
        use Cell::*;
        let grid = vec![
            vec![Exit, Empty, Empty, Empty, Empty, Empty, Empty],
            vec![Empty, Empty, Empty, Empty, Empty, Empty, Empty],
            vec![Empty, Empty, Empty, Empty, Empty, Empty, Empty],
            vec![Empty, Empty, Empty, Exit, Empty, Empty, Empty],
            vec![Empty, Empty, Empty, Empty, Empty, Empty, Empty],
            vec![Empty, Empty, Empty, Empty, Empty, Empty, Empty],
            vec![Empty, Empty, Empty, Empty, Empty, Empty, Empty],
        ];

        assert_eq!(
            calculate_distance_map(&grid),
            vec![
                vec![0, 1, 2, 3, 4, 5, 6],
                vec![1, 2, 3, 2, 3, 4, 5],
                vec![2, 3, 2, 1, 2, 3, 4],
                vec![3, 2, 1, 0, 1, 2, 3],
                vec![4, 3, 2, 1, 2, 3, 4],
                vec![5, 4, 3, 2, 3, 4, 5],
                vec![6, 5, 4, 3, 4, 5, 6],
            ]
        );
    }

    #[test]
    fn test_repulsion_force() {
        use Cell::*;
        let grid = vec![
            vec![Exit, Empty, Empty, Empty, Empty],
            vec![Empty, Empty, Empty, Agent(None), Empty],
            vec![Wall, Empty, Agent(None), Empty, Empty],
            vec![Wall, Agent(None), Empty, Exit, Empty],
            vec![Wall, Wall, Wall, Empty, Empty],
        ];

        let simulation = SimulationGrid {
            width: 5,
            height: 5,
            grid,
            distance_map: Vec::new(),
            agents_count: 0,
            agents: Vec::new(),
            distressed_agents: 0,
            params: Default::default(),
            congestion: Default::default(),
        };

        assert_eq!(simulation.repulsion(3, 1), 2.5);
        assert_eq!(simulation.repulsion(2, 2), 4.5);
        assert_eq!(simulation.repulsion(1, 2), 3.5);
    }

    #[test]
    fn test_random() {
        let elems = vec![(0, 530.0), (1, 550.0), (2, 660.0), (3, 530.0)];

        let mut count = vec![0, 0, 0, 0];

        for _ in 0..1_000_000 {
            let chosen = choose_random(elems.clone()).unwrap();
            count[chosen] += 1;
        }

        println!(
            "0: {} | 1: {} | 2: {} | 3: {}",
            (count[0] as f64) / 1000000.0,
            (count[1] as f64) / 1000000.0,
            (count[2] as f64) / 1000000.0,
            (count[3] as f64) / 1000000.0
        );

        panic!()
    }
}
