use std::{time::Instant};
use crate::vec2::Vec2;

#[allow(non_upper_case_globals)] // silly rust compiler mixs together G and g...
const g: f32 = 9.8; // g = 9.8 m.s^-1

pub struct Fluid {
    positions:  Vec<Vec2>,
    velocities: Vec<Vec2>,
    last_time: Instant,
    sim_substeps: usize,
}

impl Fluid {
    pub fn new(particle_count: usize, particle_spacing: f32, sim_substeps: usize) -> Self {
        let mut pos = Vec::<Vec2>::with_capacity(particle_count);
        let mut vel = Vec::<Vec2>::with_capacity(particle_count);
        let sqr_size = particle_count.isqrt() as i32;
        for i in 0..particle_count {
            pos.push(Vec2::new((i as i32 % sqr_size - sqr_size / 2) as f32 * particle_spacing, 
                               (i as i32 / sqr_size - sqr_size / 2) as f32 * particle_spacing));
            vel.push(Vec2::new(0.0, 0.0));
        }

        Self {
            positions: pos,
            velocities: vel,
            last_time: Instant::now(),
            sim_substeps,
        }
    }

    pub fn simulate(&mut self) {
        for _ in 0..self.sim_substeps {
            let now = Instant::now();
            let dt = now.duration_since(self.last_time).as_secs_f32();
            self.last_time = now;

            // one simulation step
            self.step(dt);
        }
    }

    fn step(&mut self, dt: f32) {
        for (pos, vel) in self.positions.iter_mut().zip(self.velocities.iter_mut()) {
            // gravity
            vel.y -= g * dt;
            *pos = *pos + *vel * dt;
        }
    }

    pub fn get_vertices(&self) -> &[Vec2] {
       &self.positions[..]
    }
}
