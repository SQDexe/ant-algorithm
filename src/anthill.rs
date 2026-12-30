/*! **Logic module** - ants managment and logic. */

use {
    core::{
        fmt::Write,
        iter::repeat_with
        },
    crate::{
        error::NoFoodSourceError,
        tech::{
            Config,
            Id
            },
        utils::Ant,
        world::World
        }
    };



/** `Anthill` strucutre, for handling `Ant`'s operations. */
#[derive(Debug, Clone)]
pub struct AntHill {
    /** Number of ants in the colony. */
    num_of_ants: usize,
    /** Container for the ants. */
    ants: Box<[Ant]>,
    /** Anthill's ID. */
    anthill_id: Id,
    /** Amount of pheromones laid out by ants. */
    pheromone: f64,
    /** Amount of food ants cosume. */
    consume_rate: u32,
    /** Whether ants return to the colony after finishing their routes. */
    do_return: bool
    }

impl AntHill {
    /** Constructor. */
    pub fn new(anthill_id: Id, config: &Config, num_of_points: usize) -> Self {
        let num_of_ants = config.ants;
        
        let ants = repeat_with(|| Ant::new(anthill_id, num_of_points))
            .take(num_of_ants)
            .collect();

        /* Create anthill */
        Self {
            num_of_ants,
            ants,
            anthill_id,
            pheromone: config.pheromone,
            consume_rate: config.rate,
            do_return: config.returns
            }
        }

    /** Make all unsatiated ants take action. */
    pub fn action(&mut self, world: &mut World) -> Result<(), NoFoodSourceError> {
        /* Precalculate condition */
        let do_ants_cosume = self.consume_rate != 0;

        /* Iter over unsatiated ants */
        for ant in self.ants.iter_mut().filter(|ant| ! ant.satiated) {
            /* Get new position, and check if it's a food source */
            let new_position = world.get_new_position(&ant.route)?;
            let food_reached = world.is_food_source(&new_position);
        
            /* Update current position, and path */
            ant.route.push(new_position);
        
            /* Actions taken upon reaching a food source */
            if food_reached {
                /* Mark ant as satiated, and cover the route */
                ant.satiated = true;
                world.cover_route(&ant.route, &[self.anthill_id], self.pheromone);

                /* If ants consume, consume the food source */
                if do_ants_cosume {
                    world.consume_food_source(new_position, self.consume_rate);
                    }

                /* If ants return, reset position, and increment the counter */
                if self.do_return {
                    ant.return_to(self.anthill_id);
                    ant.routes_counter += 1;
                    }
                }
            }

        Ok(())
        }

    /** Reset all ants. */
    pub fn reset(&mut self) {
        for ant in &mut self.ants {
            ant.reset(self.anthill_id);
            }
        }

    /** Show a table of states of all ants. */
    pub fn show(&self) {
        /* Preallocate string, 37 bytes is a rough estimate of format string length */
        let mut tmp = String::with_capacity(self.ants.len() * 37);

        /* Fill the string */
        for Ant { satiated, route, .. } in &self.ants {
            _ = writeln!(tmp, "| {:>8} | {:>3} | {}", satiated, route.len(), route);
            }

        /* Print the table */
        println!(
"| o>------- ants -------<o
| satiated | len | route
| ---------|-----|-------"
            );
        print!("{tmp}");
        println!("| o>--------------------<o");
        }

    /** `average_route_length` getter. */
    pub fn average_route_length(&self) -> f64 {
        let sum: usize = self.ants.iter()
            .map(|ant| ant.route.len())
            .sum();

        sum as f64 / self.num_of_ants as f64
        }
    /** `average_routes_count` getter. */
    pub fn average_routes_count(&self) -> f64 {
        let sum: usize = self.ants.iter()
            .map(|ant| ant.routes_counter as usize)
            .sum();

        sum as f64 / self.num_of_ants as f64
        }
    /** `satiated_ants_count` getter. */
    pub fn satiated_ants_count(&self) -> usize {
        self.ants.iter()
            .filter(|ant| ant.satiated)
            .count()
        }
    /** Ant's `satiated` checker. */
    pub fn has_all_ants_satiated(&self) -> bool {
        self.ants.iter()
            .all(|ant| ant.satiated)
        }
    }