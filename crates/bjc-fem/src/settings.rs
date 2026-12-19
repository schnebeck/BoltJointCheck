// BoltJointCheck - crates/bjc-fem/src/settings.rs
// Mesh sizes and the limits of one meshing run.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::{Duration, Instant};

use bjc_core::geometry::joint_bounds;
use bjc_core::model::Joint;

use crate::finding::Finding;

/// Factor on the sizes when a mesh is coarsened after a limit was reached.
pub const COARSENING: f64 = 1.6;
/// Corners of a hole circle on the coarse level.
pub const PLAIN_SEGMENTS: usize = 8;
/// Smallest angle the refinement aims at on the coarse level, in degrees.
pub const PLAIN_ANGLE: f64 = 20.0;
/// Nodes the coarse level aims at.
pub const COARSE_NODES: usize = 8_000;
/// Nodes the fine level aims at.
pub const FINE_NODES: usize = 45_000;
/// Most nodes of a mesh of the coarse level. The run time grows with the
/// power 1.8 of the node count: on eight cores the flange sample needs
/// 5.3 s with 14 890 nodes and a plate of the same size 56 s with 56 055.
/// The coarse flange needs 18 s on two cores, so 28 000 nodes take about
/// 55 s there.
pub const COARSE_CEILING: usize = 28_000;
/// Most nodes of a mesh of the fine level, twice its aim: with the same
/// power 90 000 nodes take a little over two minutes on eight cores.
pub const FINE_CEILING: usize = 90_000;
/// Layers at least through a body without a counterbore floor. Quadratic
/// elements follow bending with one layer as well; a mesh above its ceiling
/// gets one layer there first.
pub const THIN_LAYERS: usize = 2;

#[derive(Debug, Clone, PartialEq)]
pub struct MeshSettings {
    /// Target edge length away from the holes.
    pub size: f64,
    /// Target height of a layer of elements.
    pub layer: f64,
    /// Smallest number of segments of a hole circle.
    pub hole_segments: usize,
    /// Smallest angle the refinement of the plan aims at, in degrees.
    pub angle: f64,
    /// Number of nodes the level aims at. With a value the mesher changes
    /// the sizes until the mesh has about that many nodes, so small and
    /// large joints get meshes of comparable size.
    pub node_target: Option<usize>,
    /// Number of nodes the mesh is brought below, if it can be, with fewer
    /// layers through thin bodies and longer edges.
    pub node_ceiling: Option<usize>,
    /// Layers at least through a body without a counterbore floor.
    pub thin_layers: usize,
    /// Upper bound of the number of nodes.
    pub node_limit: usize,
    /// Upper bound of the meshing time.
    pub time_limit: Duration,
}

impl MeshSettings {
    /// Settings whose edge length is the longest extent of the joint divided
    /// by `divisions`; the extent is the larger of the plan size and the
    /// height of the stack.
    pub fn for_joint(joint: &Joint, divisions: f64, hole_segments: usize) -> MeshSettings {
        let plan = joint_bounds(joint).map_or(1.0, |bounds| bounds.width().max(bounds.height()));
        let stack: f64 = joint.bodies.iter().map(|body| body.thickness).sum();
        let extent = if stack.is_finite() {
            plan.max(stack)
        } else {
            plan
        };
        let size = extent / divisions.max(1.0);
        MeshSettings {
            size,
            layer: size,
            hole_segments,
            angle: 25.0,
            node_target: None,
            node_ceiling: None,
            thin_layers: THIN_LAYERS,
            node_limit: 400_000,
            time_limit: Duration::from_secs(60),
        }
    }

    /// The coarse level: few segments at the holes, a flatter grading away
    /// from them and about `COARSE_NODES` nodes.
    pub fn coarse(joint: &Joint) -> MeshSettings {
        MeshSettings {
            angle: PLAIN_ANGLE,
            node_target: Some(COARSE_NODES),
            node_ceiling: Some(COARSE_CEILING),
            ..MeshSettings::for_joint(joint, 16.0, PLAIN_SEGMENTS)
        }
    }

    /// The fine level with about `FINE_NODES` nodes.
    pub fn fine(joint: &Joint) -> MeshSettings {
        MeshSettings {
            node_target: Some(FINE_NODES),
            node_ceiling: Some(FINE_CEILING),
            ..MeshSettings::for_joint(joint, 32.0, 16)
        }
    }

    /// The same settings with all lengths times the factor.
    pub fn scaled(&self, factor: f64) -> MeshSettings {
        MeshSettings {
            size: self.size * factor,
            layer: self.layer * factor,
            ..self.clone()
        }
    }

    /// The same settings with an edge length of at most `size`.
    pub fn within(&self, size: f64) -> MeshSettings {
        MeshSettings {
            size: if size > 0.0 {
                self.size.min(size)
            } else {
                self.size
            },
            ..self.clone()
        }
    }

    /// The same settings with longer edges and higher layers. The holes keep
    /// their segments: fewer of them leave thin cells in the bearing rings,
    /// which the refinement then fills with more points than before.
    pub fn coarser(&self) -> MeshSettings {
        self.scaled(COARSENING)
    }

    /// The same sizes with the features of the coarse level: the fewest
    /// corners per hole and the flattest grading.
    pub fn plain(&self) -> MeshSettings {
        MeshSettings {
            hole_segments: self.hole_segments.min(PLAIN_SEGMENTS),
            angle: self.angle.min(PLAIN_ANGLE),
            ..self.clone()
        }
    }

    pub fn checked(&self) -> Result<(), Finding> {
        let positive = |value: f64| value.is_finite() && value > 0.0;
        let usable = positive(self.size) && positive(self.layer) && self.hole_segments >= 6;
        let graded = self.angle >= 10.0 && self.angle <= 30.0;
        if usable && graded && self.node_limit > 0 && self.node_target != Some(0) {
            Ok(())
        } else {
            Err(Finding::Settings)
        }
    }
}

/// Start and time limit of one run.
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    start: Instant,
    limit: Duration,
}

impl Clock {
    pub fn start(limit: Duration) -> Clock {
        Clock {
            start: Instant::now(),
            limit,
        }
    }

    pub fn seconds(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }

    /// Fails with the time finding once the limit has passed.
    pub fn check(&self) -> Result<(), Finding> {
        if self.start.elapsed() > self.limit {
            Err(Finding::TimeLimit)
        } else {
            Ok(())
        }
    }
}
