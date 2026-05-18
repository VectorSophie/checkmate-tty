use glam::Vec3;

pub struct Particle {
    pub position: Vec3,
    pub velocity: Vec3,
    pub lifetime: f32,
    pub age: f32,
    pub ch: char,
}

impl Particle {
    pub fn alive(&self) -> bool {
        self.age < self.lifetime
    }

    pub fn update(&mut self, dt: f32) {
        self.age += dt;
        self.position += self.velocity * dt;
        self.velocity.y -= 2.0 * dt; // gravity
    }

    pub fn brightness(&self) -> f32 {
        1.0 - (self.age / self.lifetime).min(1.0)
    }
}

pub struct ParticleSystem {
    pub particles: Vec<Particle>,
    max_particles: usize,
}

impl ParticleSystem {
    pub fn new(max: usize) -> Self {
        Self {
            particles: Vec::with_capacity(max),
            max_particles: max,
        }
    }

    /// Spawn a burst of particles at world position.
    pub fn burst(&mut self, pos: Vec3, count: usize) {
        use std::f32::consts::TAU;
        let chars = ['.', '*', '+', '`', '\''];
        for i in 0..count {
            if self.particles.len() >= self.max_particles {
                break;
            }
            let angle = (i as f32 / count as f32) * TAU;
            let speed = 1.5 + (i % 3) as f32 * 0.5;
            let vel = Vec3::new(angle.cos() * speed, 2.0 + (i % 4) as f32 * 0.3, angle.sin() * speed);
            self.particles.push(Particle {
                position: pos,
                velocity: vel,
                lifetime: 0.6 + (i % 5) as f32 * 0.1,
                age: 0.0,
                ch: chars[i % chars.len()],
            });
        }
    }

    pub fn update(&mut self, dt: f32) {
        for p in &mut self.particles {
            p.update(dt);
        }
        self.particles.retain(|p| p.alive());
    }
}
