// BoltJointCheck - crates/bjc-core/src/fem.rs
// Data of a joint for the finite element calculation: support, load face, mesh level.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The finite element model needs two things that rigid body mechanics does
//! not know: where the joint is held and through which face the loads enter
//! it. Both are whole faces of a body.

use serde::{Deserialize, Serialize};

use crate::fem_solid::SolidSettings;
use crate::model::Body;

/// A face of a clamped body: its lower face, its upper face or its lateral
/// surface along the outline; with an adjoining structure also its free
/// end and its lateral surfaces. Lower and upper face leave out the area
/// the structure covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Face {
    #[default]
    Bottom,
    Top,
    Outer,
    /// Free end of the adjoining structure.
    End,
    /// Outer lateral surface of the adjoining structure.
    AdjoiningOuter,
    /// Inner lateral surface of a hollow adjoining structure.
    AdjoiningInner,
}

impl Face {
    pub const ALL: [Face; 6] = [
        Face::Bottom,
        Face::Top,
        Face::Outer,
        Face::End,
        Face::AdjoiningOuter,
        Face::AdjoiningInner,
    ];

    /// Whether the body `body` has this face.
    pub fn exists_on(self, body: &Body) -> bool {
        match self {
            Face::Bottom | Face::Top | Face::Outer => true,
            Face::End | Face::AdjoiningOuter => body.adjoining.is_some(),
            Face::AdjoiningInner => body.adjoining.is_some_and(|part| part.wall.is_some()),
        }
    }
}

/// A face of the body with the index `body`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BodyFace {
    pub body: usize,
    pub face: Face,
}

/// How the held face holds its cross-section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CrossSection {
    /// Every node of the held face keeps its place.
    #[default]
    Held,
    /// The held face keeps its place along its own surface and may change
    /// its cross-section: a lateral face moves freely along its normal, a
    /// lower, upper or end face in its plane.
    Free,
}

impl CrossSection {
    pub fn is_held(&self) -> bool {
        *self == CrossSection::Held
    }
}

/// Fineness of the mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeshLevel {
    #[default]
    Coarse,
    Fine,
}

impl MeshLevel {
    pub const ALL: [MeshLevel; 2] = [MeshLevel::Coarse, MeshLevel::Fine];
}

/// Model of the bolt in the finite element calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoltModel {
    /// Chain of beams and end springs with the axial and bending
    /// resilience of VDI 2230 Blatt 1, Eq. (19) to (34).
    #[default]
    Guideline,
    /// Plain cylinder of the nominal diameter over the clamp length with
    /// the end springs of head and engaged thread of Blatt 1, as solid
    /// bolt models have it.
    Cylinder,
    /// Solid of model class III, VDI 2230 Blatt 2, 7.2.2.5.
    Solid,
}

impl BoltModel {
    pub const ALL: [BoltModel; 3] = [BoltModel::Guideline, BoltModel::Cylinder, BoltModel::Solid];

    pub fn is_guideline(&self) -> bool {
        *self == BoltModel::Guideline
    }
}

/// How the ends of a bolt hold on to their bearing rings: the ring under
/// the head and the ring under the nut or the wall of the tapped hole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeadCoupling {
    /// The bolt end follows the weighted mean motion of the ring, which
    /// keeps its own deformation.
    #[default]
    Distributing,
    /// The ring moves as one rigid piece with the bolt end.
    Rigid,
}

impl HeadCoupling {
    pub const ALL: [HeadCoupling; 2] = [HeadCoupling::Distributing, HeadCoupling::Rigid];

    pub fn is_distributing(&self) -> bool {
        *self == HeadCoupling::Distributing
    }
}

/// Settings of the finite element calculation of a joint.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
#[serde(deny_unknown_fields)]
pub struct FemSetup {
    /// Face that is held; without a value the lower face of the first body.
    pub support: Option<BodyFace>,
    /// Face through which the loads enter; without a value the free end of
    /// an adjoining structure on a body other than the held one, else the
    /// upper face of the last body.
    pub load: Option<BodyFace>,
    pub mesh: MeshLevel,
    /// Whether the held face may change its cross-section.
    #[serde(skip_serializing_if = "CrossSection::is_held")]
    pub cross_section: CrossSection,
    /// Preload of every bolt in N; without a value F_Mzul / alpha_A of the
    /// fastener type.
    pub preload: Option<f64>,
    /// Model of the bolts.
    #[serde(skip_serializing_if = "BoltModel::is_guideline")]
    pub bolt: BoltModel,
    /// Coupling of the bolt ends to their bearing rings.
    #[serde(skip_serializing_if = "HeadCoupling::is_distributing")]
    pub coupling: HeadCoupling,
    /// Settings of the solid bolt.
    #[serde(skip_serializing_if = "SolidSettings::is_default")]
    pub solid: SolidSettings,
}

impl FemSetup {
    pub fn is_default(&self) -> bool {
        *self == FemSetup::default()
    }

    /// The held face.
    pub fn support_face(&self) -> BodyFace {
        self.support.unwrap_or(BodyFace {
            body: 0,
            face: Face::Bottom,
        })
    }

    /// The face of the loads in a joint of the bodies `bodies`. A structure
    /// on the last body goes before one on the first.
    pub fn load_face(&self, bodies: &[Body]) -> BodyFace {
        if let Some(face) = self.load {
            return face;
        }
        let held = self.support_face().body;
        let last = bodies.len().saturating_sub(1);
        let carries = |body: &usize| *body != held && bodies[*body].adjoining.is_some();
        let structure = [last, 0]
            .into_iter()
            .filter(|body| *body < bodies.len())
            .find(carries);
        match structure {
            Some(body) => BodyFace {
                body,
                face: Face::End,
            },
            None => BodyFace {
                body: last,
                face: Face::Top,
            },
        }
    }
}
