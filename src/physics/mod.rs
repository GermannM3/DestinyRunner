//! Physics system for collision detection and response
//! Author: MiniMax Agent

use crate::core::*;
use crate::core::CollisionEvent;
use glam::{Vec3, Quat};
use wasm_bindgen::JsValue;
use std::collections::HashMap;
// use kengaai_physics::PhysicsEngine;

/// Placeholder for PhysicsEngine
#[derive(Debug)]
pub struct PhysicsEngine {
    // Empty for now
}

impl PhysicsEngine {
    pub fn new() -> Result<Self, wasm_bindgen::JsValue> {
        Ok(Self {})
    }
    
    pub fn step(&self, _delta_time: f32, _gravity: glam::Vec3) {
        // TODO: Implement physics simulation
    }
}

/// Physics world managing all physics simulations
#[derive(Debug)]
pub struct PhysicsWorld {
    pub physics_engine: PhysicsEngine,
    pub rigid_bodies: HashMap<EntityId, RigidBody>,
    pub static_colliders: Vec<StaticCollider>,
    pub collision_events: Vec<CollisionEvent>,
    pub gravity: Vec3,
    pub time_step: f32,
    pub collision_layers: CollisionLayers,
    pub debug_draw: bool,
}

/// Rigid body for dynamic physics objects
#[derive(Debug, Clone)]
pub struct RigidBody {
    pub entity_id: EntityId,
    pub position: Vec3,
    pub rotation: Quat,
    pub velocity: Vec3,
    pub angular_velocity: Vec3,
    pub mass: f32,
    pub inverse_mass: f32,
    pub restitution: f32,
    pub friction: f32,
    pub drag: f32,
    pub angular_drag: f32,
    pub collider: Collider,
    pub body_type: RigidBodyType,
    pub collision_layer: u32,
    pub collision_mask: u32,
    pub is_active: bool,
    pub is_sleeping: bool,
    pub sleep_threshold: f32,
}

/// Static collider for non-moving collision geometry
#[derive(Debug, Clone)]
pub struct StaticCollider {
    pub id: u32,
    pub position: Vec3,
    pub rotation: Quat,
    pub collider: Collider,
    pub material: PhysicsMaterial,
    pub collision_layer: u32,
    pub is_trigger: bool,
}

/// Collider shapes
#[derive(Debug, Clone)]
pub enum Collider {
    Box { size: Vec3 },
    Sphere { radius: f32 },
    Capsule { height: f32, radius: f32 },
    Cylinder { height: f32, radius: f32 },
    Mesh { vertices: Vec<Vec3>, indices: Vec<u32> },
    ConvexHull { points: Vec<Vec3> },
}

/// Rigid body types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RigidBodyType {
    Dynamic,    // Affected by forces
    Kinematic,  // Moved by script, affects others
    Static,     // Never moves
}

/// Physics material properties
#[derive(Debug, Clone, Copy)]
pub struct PhysicsMaterial {
    pub friction: f32,
    pub restitution: f32,
    pub density: f32,
}

/// Collision layer configuration
#[derive(Debug, Clone)]
pub struct CollisionLayers {
    pub player: u32,
    pub enemy: u32,
    pub projectile: u32,
    pub environment: u32,
    pub pickup: u32,
    pub trigger: u32,
}

/// Ray casting result
#[derive(Debug, Clone)]
pub struct RaycastHit {
    pub entity_id: Option<EntityId>,
    pub point: Vec3,
    pub normal: Vec3,
    pub distance: f32,
    pub collider_id: u32,
}

/// Contact point information
#[derive(Debug, Clone, Copy)]
pub struct ContactPoint {
    pub position: Vec3,
    pub normal: Vec3,
    pub penetration: f32,
    pub impulse: f32,
}

/// Force types that can be applied
#[derive(Debug, Clone, Copy)]
pub enum ForceMode {
    Force,          // Continuous force
    Impulse,        // Instant velocity change
    VelocityChange, // Instant velocity change ignoring mass
    Acceleration,   // Continuous acceleration
}

fn update_rigid_body(rigid_body: &mut RigidBody, gravity: Vec3, delta_time: f32) {
    if rigid_body.body_type != RigidBodyType::Dynamic {
        return;
    }
    
    // Apply gravity
    if rigid_body.inverse_mass > 0.0 {
        rigid_body.velocity += gravity * delta_time;
    }
    
    // Apply drag
    rigid_body.velocity *= (1.0 - rigid_body.drag * delta_time).max(0.0);
    rigid_body.angular_velocity *= (1.0 - rigid_body.angular_drag * delta_time).max(0.0);
    
    // Update position and rotation
    rigid_body.position += rigid_body.velocity * delta_time;
    
    if rigid_body.angular_velocity.length() > 0.0 {
        let angular_displacement = rigid_body.angular_velocity * delta_time;
        let rotation_quat = Quat::from_scaled_axis(angular_displacement);
        rigid_body.rotation = (rigid_body.rotation * rotation_quat).normalize();
    }
    
    // Check if body should sleep
    let kinetic_energy = 0.5 * rigid_body.mass * rigid_body.velocity.length_squared() +
                        0.5 * rigid_body.angular_velocity.length_squared();
    
    if kinetic_energy < rigid_body.sleep_threshold {
        rigid_body.is_sleeping = true;
        rigid_body.velocity = Vec3::ZERO;
        rigid_body.angular_velocity = Vec3::ZERO;
    }
}

impl PhysicsWorld {
    pub fn new() -> Result<Self, wasm_bindgen::JsValue> {
        Ok(Self {
            physics_engine: PhysicsEngine::new()?,
            rigid_bodies: HashMap::new(),
            static_colliders: Vec::new(),
            collision_events: Vec::new(),
            gravity: Vec3::new(0.0, -9.81, 0.0),
            time_step: 1.0 / 60.0,
            collision_layers: CollisionLayers::default(),
            debug_draw: false,
        })
    }
    
    pub fn step(&mut self, delta_time: f32) {
        // Clear previous frame collision events
        self.collision_events.clear();
        
        // Update physics simulation
        self.physics_engine.step(delta_time, self.gravity);
        
        // Update rigid bodies
        let active_ids: Vec<_> = self.rigid_bodies.iter()
            .filter(|(_, rb)| rb.is_active && !rb.is_sleeping)
            .map(|(id, _)| *id)
            .collect();
        for id in active_ids {
            if let Some(rigid_body) = self.rigid_bodies.get_mut(&id) {
                update_rigid_body(rigid_body, self.gravity, delta_time);
            }
        }
        
        // Detect and resolve collisions
        self.detect_collisions();
        self.resolve_collisions();
        
        // Update sleeping states
        self.update_sleeping_states();
    }
    
    fn detect_collisions(&mut self) {
        // Check rigid body vs rigid body collisions
        let body_ids: Vec<EntityId> = self.rigid_bodies.keys().copied().collect();
        
        for i in 0..body_ids.len() {
            for j in (i + 1)..body_ids.len() {
                let (id_a, id_b) = (body_ids[i], body_ids[j]);
                
                if let (Some(body_a), Some(body_b)) = 
                    (self.rigid_bodies.get(&id_a), self.rigid_bodies.get(&id_b)) {
                    
                    if self.can_collide(body_a, body_b) {
                        if let Some(contact) = self.test_collision(&body_a.collider, body_a.position, 
                                                                 &body_b.collider, body_b.position) {
                            self.collision_events.push(CollisionEvent {
                                entity_a: id_a,
                                entity_b: id_b,
                                contact_point: contact.position,
                                contact_normal: contact.normal,
                                penetration_depth: contact.penetration,
                            });
                        }
                    }
                }
            }
        }
        
        // Check rigid body vs static collider collisions
        for (entity_id, body) in &self.rigid_bodies {
            for static_collider in &self.static_colliders {
                if self.can_collide_with_static(body, static_collider) {
                    if let Some(contact) = self.test_collision(&body.collider, body.position,
                                                             &static_collider.collider, static_collider.position) {
                        self.collision_events.push(CollisionEvent {
                            entity_a: *entity_id,
                            entity_b: static_collider.id as u64, // Convert to EntityId
                            contact_point: contact.position,
                            contact_normal: contact.normal,
                            penetration_depth: contact.penetration,
                        });
                    }
                }
            }
        }
    }
    
    fn can_collide(&self, body_a: &RigidBody, body_b: &RigidBody) -> bool {
        body_a.is_active && body_b.is_active &&
        (body_a.collision_layer & body_b.collision_mask) != 0 &&
        (body_b.collision_layer & body_a.collision_mask) != 0
    }
    
    fn can_collide_with_static(&self, body: &RigidBody, static_collider: &StaticCollider) -> bool {
        body.is_active &&
        (body.collision_layer & static_collider.collision_layer) != 0
    }
    
    fn test_collision(&self, collider_a: &Collider, pos_a: Vec3, 
                     collider_b: &Collider, pos_b: Vec3) -> Option<ContactPoint> {
        match (collider_a, collider_b) {
            (Collider::Sphere { radius: r1 }, Collider::Sphere { radius: r2 }) => {
                self.sphere_sphere_collision(pos_a, *r1, pos_b, *r2)
            },
            (Collider::Box { size: s1 }, Collider::Box { size: s2 }) => {
                self.box_box_collision(pos_a, *s1, pos_b, *s2)
            },
            (Collider::Sphere { radius }, Collider::Box { size }) => {
                self.sphere_box_collision(pos_a, *radius, pos_b, *size)
            },
            (Collider::Box { size }, Collider::Sphere { radius }) => {
                self.sphere_box_collision(pos_b, *radius, pos_a, *size)
                    .map(|mut contact| {
                        contact.normal = -contact.normal;
                        contact
                    })
            },
            _ => None, // Other collision combinations not implemented
        }
    }
    
    fn sphere_sphere_collision(&self, pos_a: Vec3, radius_a: f32, 
                              pos_b: Vec3, radius_b: f32) -> Option<ContactPoint> {
        let direction = pos_b - pos_a;
        let distance = direction.length();
        let combined_radius = radius_a + radius_b;
        
        if distance < combined_radius && distance > 0.0 {
            let normal = direction / distance;
            let penetration = combined_radius - distance;
            let contact_point = pos_a + normal * radius_a;
            
            Some(ContactPoint {
                position: contact_point,
                normal,
                penetration,
                impulse: 0.0,
            })
        } else {
            None
        }
    }
    
    fn box_box_collision(&self, pos_a: Vec3, size_a: Vec3, 
                        pos_b: Vec3, size_b: Vec3) -> Option<ContactPoint> {
        let half_a = size_a * 0.5;
        let half_b = size_b * 0.5;
        
        let min_a = pos_a - half_a;
        let max_a = pos_a + half_a;
        let min_b = pos_b - half_b;
        let max_b = pos_b + half_b;
        
        // AABB overlap test
        if max_a.x >= min_b.x && min_a.x <= max_b.x &&
           max_a.y >= min_b.y && min_a.y <= max_b.y &&
           max_a.z >= min_b.z && min_a.z <= max_b.z {
            
            // Calculate penetration on each axis
            let overlap_x = (max_a.x - min_b.x).min(max_b.x - min_a.x);
            let overlap_y = (max_a.y - min_b.y).min(max_b.y - min_a.y);
            let overlap_z = (max_a.z - min_b.z).min(max_b.z - min_a.z);
            
            // Find minimum overlap (separation axis)
            let (penetration, normal) = if overlap_x < overlap_y && overlap_x < overlap_z {
                (overlap_x, if pos_a.x < pos_b.x { Vec3::NEG_X } else { Vec3::X })
            } else if overlap_y < overlap_z {
                (overlap_y, if pos_a.y < pos_b.y { Vec3::NEG_Y } else { Vec3::Y })
            } else {
                (overlap_z, if pos_a.z < pos_b.z { Vec3::NEG_Z } else { Vec3::Z })
            };
            
            let contact_point = (pos_a + pos_b) * 0.5;
            
            Some(ContactPoint {
                position: contact_point,
                normal,
                penetration,
                impulse: 0.0,
            })
        } else {
            None
        }
    }
    
    fn sphere_box_collision(&self, sphere_pos: Vec3, radius: f32, 
                           box_pos: Vec3, box_size: Vec3) -> Option<ContactPoint> {
        let half_size = box_size * 0.5;
        let box_min = box_pos - half_size;
        let box_max = box_pos + half_size;
        
        // Find closest point on box to sphere center
        let closest_point = Vec3::new(
            sphere_pos.x.clamp(box_min.x, box_max.x),
            sphere_pos.y.clamp(box_min.y, box_max.y),
            sphere_pos.z.clamp(box_min.z, box_max.z),
        );
        
        let direction = sphere_pos - closest_point;
        let distance = direction.length();
        
        if distance < radius {
            let normal = if distance > 0.0 {
                direction / distance
            } else {
                Vec3::Y // Default normal if sphere center is inside box
            };
            
            let penetration = radius - distance;
            
            Some(ContactPoint {
                position: closest_point,
                normal,
                penetration,
                impulse: 0.0,
            })
        } else {
            None
        }
    }
    
    fn resolve_collisions(&mut self) {
        let collision_events: Vec<_> = self.collision_events.iter().cloned().collect();
        for event in collision_events {
            self.resolve_collision_pair(event.entity_a, event.entity_b, &event);
        }
    }
    
    fn resolve_collision_pair(&mut self, id_a: EntityId, id_b: EntityId, event: &CollisionEvent) {
        // Get mutable references to both bodies
        let (body_a_data, body_b_data) = {
            let body_a = self.rigid_bodies.get(&id_a);
            let body_b = self.rigid_bodies.get(&id_b);
            
            match (body_a, body_b) {
                (Some(a), Some(b)) => {
                    ((a.mass, a.restitution, a.friction, a.body_type),
                     (b.mass, b.restitution, b.friction, b.body_type))
                },
                _ => return, // One or both bodies don't exist
            }
        };
        
        // Calculate impulse
        let relative_velocity = self.rigid_bodies[&id_b].velocity - self.rigid_bodies[&id_a].velocity;
        let velocity_along_normal = relative_velocity.dot(event.contact_normal);
        
        // Don't resolve if velocities are separating
        if velocity_along_normal > 0.0 {
            return;
        }
        
        // Calculate restitution
        let restitution = body_a_data.1.min(body_b_data.1);
        
        // Calculate impulse scalar
        let mut impulse_scalar = -(1.0 + restitution) * velocity_along_normal;
        impulse_scalar /= body_a_data.0.recip() + body_b_data.0.recip();
        
        // Apply impulse
        let impulse = event.contact_normal * impulse_scalar;
        
        if body_a_data.3 == RigidBodyType::Dynamic {
            if let Some(body_a) = self.rigid_bodies.get_mut(&id_a) {
                body_a.velocity -= impulse * body_a.inverse_mass;
                body_a.is_sleeping = false;
            }
        }
        
        if body_b_data.3 == RigidBodyType::Dynamic {
            if let Some(body_b) = self.rigid_bodies.get_mut(&id_b) {
                body_b.velocity += impulse * body_b.inverse_mass;
                body_b.is_sleeping = false;
            }
        }
        
        // Positional correction to prevent sinking
        let correction_percent = 0.8;
        let correction_slop = 0.01;
        let correction = event.contact_normal * 
                        (event.penetration_depth - correction_slop).max(0.0) *
                        correction_percent / (body_a_data.0.recip() + body_b_data.0.recip());
        
        if body_a_data.3 == RigidBodyType::Dynamic {
            if let Some(body_a) = self.rigid_bodies.get_mut(&id_a) {
                body_a.position -= correction * body_a.inverse_mass;
            }
        }
        
        if body_b_data.3 == RigidBodyType::Dynamic {
            if let Some(body_b) = self.rigid_bodies.get_mut(&id_b) {
                body_b.position += correction * body_b.inverse_mass;
            }
        }
    }
    
    fn update_sleeping_states(&mut self) {
        for body in self.rigid_bodies.values_mut() {
            if body.is_sleeping {
                // Wake up if collision occurred
                for event in &self.collision_events {
                    if event.entity_a == body.entity_id || event.entity_b == body.entity_id {
                        body.is_sleeping = false;
                        break;
                    }
                }
            }
        }
    }
    
    // Public API methods
    pub fn add_rigid_body(&mut self, entity_id: EntityId, body: RigidBody) {
        self.rigid_bodies.insert(entity_id, body);
    }
    
    pub fn remove_rigid_body(&mut self, entity_id: EntityId) {
        self.rigid_bodies.remove(&entity_id);
    }
    
    pub fn add_static_collider(&mut self, collider: StaticCollider) {
        self.static_colliders.push(collider);
    }
    
    pub fn apply_force(&mut self, entity_id: EntityId, force: Vec3, force_mode: ForceMode) {
        if let Some(body) = self.rigid_bodies.get_mut(&entity_id) {
            match force_mode {
                ForceMode::Force => {
                    body.velocity += force * body.inverse_mass * self.time_step;
                },
                ForceMode::Impulse => {
                    body.velocity += force * body.inverse_mass;
                },
                ForceMode::VelocityChange => {
                    body.velocity += force;
                },
                ForceMode::Acceleration => {
                    body.velocity += force * self.time_step;
                },
            }
            body.is_sleeping = false;
        }
    }
    
    pub fn set_velocity(&mut self, entity_id: EntityId, velocity: Vec3) {
        if let Some(body) = self.rigid_bodies.get_mut(&entity_id) {
            body.velocity = velocity;
            body.is_sleeping = false;
        }
    }
    
    pub fn get_velocity(&self, entity_id: EntityId) -> Option<Vec3> {
        self.rigid_bodies.get(&entity_id).map(|body| body.velocity)
    }
    
    pub fn raycast(&self, origin: Vec3, direction: Vec3, max_distance: f32) -> Option<RaycastHit> {
        let mut closest_hit: Option<RaycastHit> = None;
        let mut closest_distance = max_distance;
        
        // Test against rigid bodies
        for (entity_id, body) in &self.rigid_bodies {
            if let Some(hit) = self.raycast_collider(&body.collider, body.position, origin, direction, closest_distance) {
                if hit.distance < closest_distance {
                    closest_distance = hit.distance;
                    closest_hit = Some(RaycastHit {
                        entity_id: Some(*entity_id),
                        point: hit.point,
                        normal: hit.normal,
                        distance: hit.distance,
                        collider_id: 0, // Would be proper ID
                    });
                }
            }
        }
        
        // Test against static colliders
        for (i, collider) in self.static_colliders.iter().enumerate() {
            if let Some(hit) = self.raycast_collider(&collider.collider, collider.position, origin, direction, closest_distance) {
                if hit.distance < closest_distance {
                    closest_distance = hit.distance;
                    closest_hit = Some(RaycastHit {
                        entity_id: None,
                        point: hit.point,
                        normal: hit.normal,
                        distance: hit.distance,
                        collider_id: i as u32,
                    });
                }
            }
        }
        
        closest_hit
    }
    
    fn raycast_collider(&self, collider: &Collider, position: Vec3, 
                        origin: Vec3, direction: Vec3, max_distance: f32) -> Option<RaycastHit> {
        match collider {
            Collider::Sphere { radius } => {
                self.raycast_sphere(position, *radius, origin, direction, max_distance)
            },
            Collider::Box { size } => {
                self.raycast_box(position, *size, origin, direction, max_distance)
            },
            _ => None, // Other shapes not implemented
        }
    }
    
    fn raycast_sphere(&self, center: Vec3, radius: f32, origin: Vec3, 
                     direction: Vec3, max_distance: f32) -> Option<RaycastHit> {
        let oc = origin - center;
        let a = direction.dot(direction);
        let b = 2.0 * oc.dot(direction);
        let c = oc.dot(oc) - radius * radius;
        
        let discriminant = b * b - 4.0 * a * c;
        if discriminant < 0.0 {
            return None;
        }
        
        let sqrt_discriminant = discriminant.sqrt();
        let t1 = (-b - sqrt_discriminant) / (2.0 * a);
        let t2 = (-b + sqrt_discriminant) / (2.0 * a);
        
        let t = if t1 > 0.0 { t1 } else { t2 };
        
        if t > 0.0 && t <= max_distance {
            let hit_point = origin + direction * t;
            let normal = (hit_point - center).normalize();
            
            Some(RaycastHit {
                entity_id: None,
                point: hit_point,
                normal,
                distance: t,
                collider_id: 0,
            })
        } else {
            None
        }
    }
    
    fn raycast_box(&self, center: Vec3, size: Vec3, origin: Vec3, 
                  direction: Vec3, max_distance: f32) -> Option<RaycastHit> {
        let half_size = size * 0.5;
        let box_min = center - half_size;
        let box_max = center + half_size;
        
        let inv_dir = Vec3::new(
            if direction.x.abs() > 1e-6 { 1.0 / direction.x } else { f32::INFINITY },
            if direction.y.abs() > 1e-6 { 1.0 / direction.y } else { f32::INFINITY },
            if direction.z.abs() > 1e-6 { 1.0 / direction.z } else { f32::INFINITY },
        );
        
        let t1 = (box_min - origin) * inv_dir;
        let t2 = (box_max - origin) * inv_dir;
        
        let t_min = t1.min(t2);
        let t_max = t1.max(t2);
        
        let t_enter = t_min.x.max(t_min.y).max(t_min.z);
        let t_exit = t_max.x.min(t_max.y).min(t_max.z);
        
        if t_enter <= t_exit && t_enter > 0.0 && t_enter <= max_distance {
            let hit_point = origin + direction * t_enter;
            
            // Calculate normal based on which face was hit
            let normal = if (hit_point.x - box_min.x).abs() < 1e-6 {
                Vec3::NEG_X
            } else if (hit_point.x - box_max.x).abs() < 1e-6 {
                Vec3::X
            } else if (hit_point.y - box_min.y).abs() < 1e-6 {
                Vec3::NEG_Y
            } else if (hit_point.y - box_max.y).abs() < 1e-6 {
                Vec3::Y
            } else if (hit_point.z - box_min.z).abs() < 1e-6 {
                Vec3::NEG_Z
            } else {
                Vec3::Z
            };
            
            Some(RaycastHit {
                entity_id: None,
                point: hit_point,
                normal,
                distance: t_enter,
                collider_id: 0,
            })
        } else {
            None
        }
    }
    
    pub fn get_collision_events(&self) -> &[CollisionEvent] {
        &self.collision_events
    }
    
    pub fn set_gravity(&mut self, gravity: Vec3) {
        self.gravity = gravity;
    }
    
    pub fn enable_debug_draw(&mut self, enable: bool) {
        self.debug_draw = enable;
    }
}

impl Default for CollisionLayers {
    fn default() -> Self {
        Self {
            player: 1 << 0,      // Layer 0
            enemy: 1 << 1,       // Layer 1
            projectile: 1 << 2,  // Layer 2
            environment: 1 << 3, // Layer 3
            pickup: 1 << 4,      // Layer 4
            trigger: 1 << 5,     // Layer 5
        }
    }
}

impl Default for PhysicsMaterial {
    fn default() -> Self {
        Self {
            friction: 0.5,
            restitution: 0.0,
            density: 1.0,
        }
    }
}

impl RigidBody {
    pub fn new_dynamic(entity_id: EntityId, position: Vec3, collider: Collider, mass: f32) -> Self {
        Self {
            entity_id,
            position,
            rotation: Quat::IDENTITY,
            velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            mass,
            inverse_mass: if mass > 0.0 { 1.0 / mass } else { 0.0 },
            restitution: 0.3,
            friction: 0.5,
            drag: 0.01,
            angular_drag: 0.05,
            collider,
            body_type: RigidBodyType::Dynamic,
            collision_layer: 1,
            collision_mask: 0xFFFFFFFF,
            is_active: true,
            is_sleeping: false,
            sleep_threshold: 0.01,
        }
    }
    
    pub fn new_kinematic(entity_id: EntityId, position: Vec3, collider: Collider) -> Self {
        Self {
            entity_id,
            position,
            rotation: Quat::IDENTITY,
            velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            mass: 0.0,
            inverse_mass: 0.0,
            restitution: 0.0,
            friction: 0.5,
            drag: 0.0,
            angular_drag: 0.0,
            collider,
            body_type: RigidBodyType::Kinematic,
            collision_layer: 1,
            collision_mask: 0xFFFFFFFF,
            is_active: true,
            is_sleeping: false,
            sleep_threshold: 0.0,
        }
    }
}

impl StaticCollider {
    pub fn new(id: u32, position: Vec3, collider: Collider) -> Self {
        Self {
            id,
            position,
            rotation: Quat::IDENTITY,
            collider,
            material: PhysicsMaterial::default(),
            collision_layer: 1 << 3, // Environment layer
            is_trigger: false,
        }
    }
    
    pub fn new_trigger(id: u32, position: Vec3, collider: Collider) -> Self {
        Self {
            id,
            position,
            rotation: Quat::IDENTITY,
            collider,
            material: PhysicsMaterial::default(),
            collision_layer: 1 << 5, // Trigger layer
            is_trigger: true,
        }
    }
}
