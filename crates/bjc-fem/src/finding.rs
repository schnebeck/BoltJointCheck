// BoltJointCheck - crates/bjc-fem/src/finding.rs
// Named findings of the mesher, the mesh check and the solver.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

/// Reason why a mesh or a solution is refused. Every refusal carries one of
/// these; nothing ends in a panic or in a silent result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Finding {
    /// The joint holds no body.
    NoBodies,
    /// A size of the body is not a positive finite number or a ring has no wall.
    BodySize { body: usize },
    /// Hole, bearing or counterbore sizes of the bolt do not fit each other.
    BoltSize { bolt: usize },
    /// Fitting the free mesh to the cone of the countersink of the bolt
    /// turns a tetrahedron over.
    Countersink { bolt: usize },
    /// The extruding mesher does not mesh the ring groove of the body.
    Groove { body: usize },
    /// The mesh settings hold a size that is not positive.
    Settings,
    /// The mesh needs more nodes than the limit allows.
    NodeLimit { nodes: usize, limit: usize },
    /// Meshing took longer than the time limit.
    TimeLimit,
    /// The plan triangulation could not reach its quality target within its vertex budget.
    Refinement,
    /// The plan triangulation rejected a point or an edge.
    Triangulation,
    /// The body owns no element.
    EmptyBody { body: usize },
    /// An element has no positive volume.
    Inverted { element: usize },
    /// A face belongs to more than two elements or the surface is not closed.
    OpenSurface { body: usize },
    /// The plan of the body does not hold the expected number of holes.
    HoleCount {
        body: usize,
        expected: usize,
        found: usize,
    },
    /// The meshed volume differs from the volume of the body.
    Volume {
        body: usize,
        expected: f64,
        found: f64,
    },
    /// The meshed volume of a body with a ring groove differs from its
    /// volume by more than a small share of the groove volume: the mesh
    /// does not form the groove. `share` is the difference over the groove
    /// volume `groove` in mm^3.
    GrooveVolume {
        body: usize,
        groove: f64,
        share: f64,
    },
    /// The meshed bearing ring differs from the ring between hole and bearing diameter.
    BearingArea {
        bolt: usize,
        expected: f64,
        found: f64,
    },
    /// An angle of the plan triangulation lies below the bound, in degrees.
    PlanAngle { found: f64, bound: f64 },
    /// An element is flatter than the bound of longest edge over smallest height.
    Aspect {
        element: usize,
        found: f64,
        bound: f64,
    },
    /// Nodes that face each other across an interface do not coincide.
    InterfacePair { interface: usize },
    /// The model names a node, element, material or coupling that does not exist,
    /// or holds a node twice.
    Model,
    /// A material has no positive modulus or a Poisson ratio outside 0 to 0.5.
    Material { material: usize },
    /// The system has more unknowns or matrix entries than the limit allows.
    SystemLimit { unknowns: usize, entries: usize },
    /// The stiffness matrix is not positive definite: a part is not held.
    NotHeld,
    /// The solution does not satisfy the equations to the required accuracy.
    Residual { found: f64 },
    /// An internal fault was caught; the payload is its message.
    Internal(String),
    /// The support or the load face names no usable face of a body.
    Setup,
    /// The resilience or the preload of a fastener type does not exist.
    Fastener { fastener: usize },
    /// A bolt has no bearing ring or no thread region in the mesh.
    BoltSets { bolt: usize },
    /// The solid bolt has no model of the head of the bolt: a countersunk
    /// head or a head on a cone.
    SolidHead { bolt: usize },
    /// The state of the interface did not settle within the rounds.
    Contact { rounds: usize },
    /// The caller has ended the calculation.
    Stopped,
    /// The calculation took longer than the time allowed.
    Duration { seconds: f64 },
}

impl Finding {
    /// Stable name of the finding for texts and logs.
    pub fn name(&self) -> &'static str {
        match self {
            Finding::NoBodies => "no_bodies",
            Finding::BodySize { .. } => "body_size",
            Finding::BoltSize { .. } => "bolt_size",
            Finding::Countersink { .. } => "countersink",
            Finding::Groove { .. } => "groove",
            Finding::Settings => "settings",
            Finding::NodeLimit { .. } => "node_limit",
            Finding::TimeLimit => "time_limit",
            Finding::Refinement => "refinement",
            Finding::Triangulation => "triangulation",
            Finding::EmptyBody { .. } => "empty_body",
            Finding::Inverted { .. } => "inverted",
            Finding::OpenSurface { .. } => "open_surface",
            Finding::HoleCount { .. } => "hole_count",
            Finding::Volume { .. } => "volume",
            Finding::GrooveVolume { .. } => "groove_volume",
            Finding::BearingArea { .. } => "bearing_area",
            Finding::PlanAngle { .. } => "plan_angle",
            Finding::Aspect { .. } => "aspect",
            Finding::InterfacePair { .. } => "interface_pair",
            Finding::Model => "model",
            Finding::Material { .. } => "material",
            Finding::SystemLimit { .. } => "system_limit",
            Finding::NotHeld => "not_held",
            Finding::Residual { .. } => "residual",
            Finding::Internal(_) => "internal",
            Finding::Setup => "setup",
            Finding::Fastener { .. } => "fastener",
            Finding::BoltSets { .. } => "bolt_sets",
            Finding::SolidHead { .. } => "solid_head",
            Finding::Contact { .. } => "contact",
            Finding::Stopped => "stopped",
            Finding::Duration { .. } => "duration",
        }
    }

    /// Whether a coarser mesh can remove the finding.
    pub fn eased_by_coarsening(&self) -> bool {
        matches!(
            self,
            Finding::NodeLimit { .. } | Finding::TimeLimit | Finding::Refinement
        )
    }
}

impl From<fem_contact::Error> for Finding {
    /// The finding of a refusal of the finite element kernel.
    fn from(error: fem_contact::Error) -> Finding {
        use fem_contact::Error;
        match error {
            Error::Model => Finding::Model,
            Error::Material { material } => Finding::Material { material },
            Error::Inverted { element } => Finding::Inverted { element },
            Error::SystemLimit { unknowns, entries } => Finding::SystemLimit { unknowns, entries },
            Error::NotHeld => Finding::NotHeld,
            Error::Residual { found } => Finding::Residual { found },
            Error::Contact { rounds } => Finding::Contact { rounds },
            Error::Stopped => Finding::Stopped,
            Error::Duration { seconds } => Finding::Duration { seconds },
        }
    }
}
