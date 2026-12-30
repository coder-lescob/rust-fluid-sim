use crate::vec2::Vec2;

pub struct Fluid {
    positions:  Vec<Vec2>,
    velocities: Vec<Vec2>,
}

impl Fluid {
    pub fn new(particle_count: usize, particle_spacing: f32) -> Self {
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
        }
    }

    pub fn get_vertices(&self) -> &[Vec2] {
       &self.positions[..]
    }
}
