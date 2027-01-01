use std::{time::Instant, f32::consts::PI};
use crate::vec2::Vec2;

#[allow(non_upper_case_globals)] // silly rust compiler mixs together G and g...
const g: f32 = 9.8; // g = 9.8 m.s^-1

pub struct Fluid<const PARTICLE_COUNT: usize>  {
    positions:  Box<[Vec2; PARTICLE_COUNT]>,
    velocities: Box<[Vec2; PARTICLE_COUNT]>,
    last_time: Instant,
    pub sim_substeps: usize,
    pub smoothing_radius: f32,
    pub mass: f32,
}

impl<const PARTICLE_COUNT: usize> Fluid<PARTICLE_COUNT> {
    pub fn new(particle_spacing: f32, sim_substeps: usize, smoothing_radius: f32, mass: f32) -> Self {
        let mut positions  = Box::new([(0.0, 0.0).into(); PARTICLE_COUNT]);
        let mut velocities = Box::new([(0.0, 0.0).into(); PARTICLE_COUNT]);
        let sqr_size = PARTICLE_COUNT.isqrt() as i32;
        for ((pos, vel), i) in positions.iter_mut()
                                                                     .zip(velocities.iter_mut())
                                                                     .zip(0..PARTICLE_COUNT) {
            *pos = Vec2::new((i as i32 % sqr_size - sqr_size / 2) as f32 * particle_spacing, 
                               (i as i32 / sqr_size - sqr_size / 2) as f32 * particle_spacing);
            *vel = Vec2::new(0.0, 0.0);
        }

        Self {
            positions,
            velocities,
            last_time: Instant::now(),
            sim_substeps,
            smoothing_radius,
            mass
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

    fn step(&mut self, _dt: f32) {
        // for (pos, vel) in self.positions.iter_mut().zip(self.velocities.iter_mut()) {
        //     // gravity
        //     vel.y -= g * dt;
        //     *pos = *pos + *vel * dt;
        // }

        println!("[INFO] density at (0, 0): {}", self.get_density_at((0.0, 0.0).into()))
    }

    fn smoothing_kernel(&self, distance: f32) -> f32 {
        let val = (self.smoothing_radius - distance).max(0.0);
        let volum = 0.5 * PI * self.smoothing_radius.powf(4.0);
        val * val * val / volum
    }

    fn get_density_at(&self, pos: Vec2) -> f32 {
        let mut density = 0.0;
        for particle_pos in self.positions.iter() {
            // get distance
            let offset = *particle_pos - pos;
            let dst = offset.length();
            
            // sum up density
            density += self.mass * self.smoothing_kernel(dst);
        }
        density
    }

    pub fn get_vertices(&self) -> &[Vec2; PARTICLE_COUNT] {
       &self.positions
    }
}
