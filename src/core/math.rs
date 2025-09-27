//! Math utilities for game development
//! Author: MiniMax Agent

use glam::{Vec3, Vec2, Quat, Mat4};
use std::f32::consts::PI;

/// Mathematical constants
pub const DEG_TO_RAD: f32 = PI / 180.0;
pub const RAD_TO_DEG: f32 = 180.0 / PI;
pub const EPSILON: f32 = 1e-6;

/// Linear interpolation between two values
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Vector3 linear interpolation
pub fn lerp_vec3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t
}

/// Quaternion spherical linear interpolation
pub fn slerp_quat(a: Quat, b: Quat, t: f32) -> Quat {
    a.slerp(b, t)
}

/// Clamp value between min and max
pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
    value.max(min).min(max)
}

/// Map value from one range to another
pub fn map_range(value: f32, from_min: f32, from_max: f32, to_min: f32, to_max: f32) -> f32 {
    let normalized = (value - from_min) / (from_max - from_min);
    lerp(to_min, to_max, normalized)
}

/// Smooth step interpolation
pub fn smooth_step(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Smoother step interpolation
pub fn smoother_step(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Distance between two 3D points
pub fn distance(a: Vec3, b: Vec3) -> f32 {
    (b - a).length()
}

/// Distance squared (faster when you don't need the actual distance)
pub fn distance_squared(a: Vec3, b: Vec3) -> f32 {
    (b - a).length_squared()
}

/// Check if two floating point numbers are approximately equal
pub fn approximately_equal(a: f32, b: f32) -> bool {
    (a - b).abs() < EPSILON
}

/// Convert degrees to radians
pub fn to_radians(degrees: f32) -> f32 {
    degrees * DEG_TO_RAD
}

/// Convert radians to degrees
pub fn to_degrees(radians: f32) -> f32 {
    radians * RAD_TO_DEG
}

/// Create rotation quaternion from Euler angles (in degrees)
pub fn euler_to_quat(pitch: f32, yaw: f32, roll: f32) -> Quat {
    Quat::from_euler(
        glam::EulerRot::YXZ,
        to_radians(yaw),
        to_radians(pitch),
        to_radians(roll)
    )
}

/// Extract Euler angles from quaternion (in degrees)
pub fn quat_to_euler(quat: Quat) -> Vec3 {
    let (yaw, pitch, roll) = quat.to_euler(glam::EulerRot::YXZ);
    Vec3::new(to_degrees(pitch), to_degrees(yaw), to_degrees(roll))
}

/// Calculate bounce vector for collision response
pub fn bounce(velocity: Vec3, normal: Vec3, restitution: f32) -> Vec3 {
    velocity - 2.0 * velocity.dot(normal) * normal * restitution
}

/// Calculate reflection vector
pub fn reflect(incident: Vec3, normal: Vec3) -> Vec3 {
    incident - 2.0 * incident.dot(normal) * normal
}

/// Spring damper system for smooth following
pub fn spring_damper(current: f32, target: f32, velocity: &mut f32, spring_strength: f32, damping: f32, delta_time: f32) -> f32 {
    let spring_force = (target - current) * spring_strength;
    let damping_force = -*velocity * damping;
    let total_force = spring_force + damping_force;
    
    *velocity += total_force * delta_time;
    current + *velocity * delta_time
}

/// Spring damper system for Vec3
pub fn spring_damper_vec3(current: Vec3, target: Vec3, velocity: &mut Vec3, spring_strength: f32, damping: f32, delta_time: f32) -> Vec3 {
    let spring_force = (target - current) * spring_strength;
    let damping_force = -*velocity * damping;
    let total_force = spring_force + damping_force;
    
    *velocity += total_force * delta_time;
    current + *velocity * delta_time
}

/// Exponential decay for smooth transitions
pub fn exponential_decay(current: f32, target: f32, decay_rate: f32, delta_time: f32) -> f32 {
    let decay_factor = (-decay_rate * delta_time).exp();
    target + (current - target) * decay_factor
}

/// Exponential decay for Vec3
pub fn exponential_decay_vec3(current: Vec3, target: Vec3, decay_rate: f32, delta_time: f32) -> Vec3 {
    let decay_factor = (-decay_rate * delta_time).exp();
    target + (current - target) * decay_factor
}

/// Calculate area of triangle
pub fn triangle_area(a: Vec3, b: Vec3, c: Vec3) -> f32 {
    let ab = b - a;
    let ac = c - a;
    ab.cross(ac).length() * 0.5
}

/// Check if point is inside triangle (2D)
pub fn point_in_triangle_2d(point: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let v0 = c - a;
    let v1 = b - a;
    let v2 = point - a;
    
    let dot00 = v0.dot(v0);
    let dot01 = v0.dot(v1);
    let dot02 = v0.dot(v2);
    let dot11 = v1.dot(v1);
    let dot12 = v1.dot(v2);
    
    let inv_denom = 1.0 / (dot00 * dot11 - dot01 * dot01);
    let u = (dot11 * dot02 - dot01 * dot12) * inv_denom;
    let v = (dot00 * dot12 - dot01 * dot02) * inv_denom;
    
    (u >= 0.0) && (v >= 0.0) && (u + v <= 1.0)
}

/// Random number generation utilities
pub mod random {
    use super::*;
    
    /// Random float between 0 and 1
    pub fn random_f32() -> f32 {
        rand::random::<f32>()
    }
    
    /// Random float between min and max
    pub fn random_range(min: f32, max: f32) -> f32 {
        min + (max - min) * random_f32()
    }
    
    /// Random Vec3 with components between -1 and 1
    pub fn random_vec3() -> Vec3 {
        Vec3::new(
            random_range(-1.0, 1.0),
            random_range(-1.0, 1.0),
            random_range(-1.0, 1.0)
        )
    }
    
    /// Random Vec3 on unit sphere
    pub fn random_unit_sphere() -> Vec3 {
        loop {
            let v = random_vec3();
            if v.length_squared() <= 1.0 {
                return v.normalize();
            }
        }
    }
    
    /// Random Vec3 in unit circle (2D in XZ plane)
    pub fn random_unit_circle() -> Vec3 {
        let angle = random_range(0.0, 2.0 * PI);
        Vec3::new(angle.cos(), 0.0, angle.sin())
    }
}

/// Easing functions for animations
pub mod easing {
    use super::*;
    
    /// Ease in quad
    pub fn ease_in_quad(t: f32) -> f32 {
        t * t
    }
    
    /// Ease out quad
    pub fn ease_out_quad(t: f32) -> f32 {
        1.0 - (1.0 - t) * (1.0 - t)
    }
    
    /// Ease in out quad
    pub fn ease_in_out_quad(t: f32) -> f32 {
        if t < 0.5 {
            2.0 * t * t
        } else {
            1.0 - (-2.0 * t + 2.0).powf(2.0) / 2.0
        }
    }
    
    /// Ease in cubic
    pub fn ease_in_cubic(t: f32) -> f32 {
        t * t * t
    }
    
    /// Ease out cubic
    pub fn ease_out_cubic(t: f32) -> f32 {
        1.0 - (1.0 - t).powf(3.0)
    }
    
    /// Ease in out cubic
    pub fn ease_in_out_cubic(t: f32) -> f32 {
        if t < 0.5 {
            4.0 * t * t * t
        } else {
            1.0 - (-2.0 * t + 2.0).powf(3.0) / 2.0
        }
    }
    
    /// Bounce ease out
    pub fn ease_out_bounce(t: f32) -> f32 {
        let n1 = 7.5625;
        let d1 = 2.75;
        
        if t < 1.0 / d1 {
            n1 * t * t
        } else if t < 2.0 / d1 {
            let t = t - 1.5 / d1;
            n1 * t * t + 0.75
        } else if t < 2.5 / d1 {
            let t = t - 2.25 / d1;
            n1 * t * t + 0.9375
        } else {
            let t = t - 2.625 / d1;
            n1 * t * t + 0.984375
        }
    }
    
    /// Elastic ease out
    pub fn ease_out_elastic(t: f32) -> f32 {
        let c4 = (2.0 * PI) / 3.0;
        
        if t == 0.0 {
            0.0
        } else if t == 1.0 {
            1.0
        } else {
            2.0_f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * c4).sin() + 1.0
        }
    }
}

/// Physics calculation utilities
pub mod physics {
    use super::*;
    
    /// Calculate projectile trajectory point
    pub fn projectile_point(initial_pos: Vec3, initial_velocity: Vec3, gravity: f32, time: f32) -> Vec3 {
        let gravity_vec = Vec3::new(0.0, -gravity, 0.0);
        initial_pos + initial_velocity * time + 0.5 * gravity_vec * time * time
    }
    
    /// Calculate time for projectile to reach target height
    pub fn projectile_time_to_height(initial_velocity_y: f32, target_height: f32, gravity: f32) -> Option<f32> {
        let discriminant = initial_velocity_y * initial_velocity_y + 2.0 * gravity * target_height;
        if discriminant < 0.0 {
            None
        } else {
            Some((-initial_velocity_y + discriminant.sqrt()) / gravity)
        }
    }
    
    /// Calculate required velocity to hit target
    pub fn calculate_launch_velocity(start: Vec3, target: Vec3, gravity: f32, arc_height: f32) -> Option<Vec3> {
        let displacement = target - start;
        let horizontal_distance = Vec3::new(displacement.x, 0.0, displacement.z).length();
        let vertical_distance = displacement.y;
        
        if horizontal_distance < EPSILON {
            return None;
        }
        
        let peak_height = vertical_distance + arc_height;
        let time_to_peak = (2.0 * peak_height / gravity).sqrt();
        let time_to_target = time_to_peak + (2.0 * arc_height / gravity).sqrt();
        
        let horizontal_velocity = horizontal_distance / time_to_target;
        let initial_vertical_velocity = gravity * time_to_peak;
        
        let horizontal_dir = Vec3::new(displacement.x, 0.0, displacement.z).normalize();
        let velocity = horizontal_dir * horizontal_velocity + Vec3::Y * initial_vertical_velocity;
        
        Some(velocity)
    }
}
