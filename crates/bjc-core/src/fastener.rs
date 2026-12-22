// BoltJointCheck - crates/bjc-core/src/fastener.rs
// Fastener type: bolt, hole, nut and washers of the bolting points that share them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

use crate::assembly::{Counterbore, HeadKind, JointKind, StrengthClass};
use crate::countersunk::Countersunk;
use crate::data::hot_strength::hot_proof_stress;
use crate::data::parts;
use crate::data::{strength, thread};
use crate::eccentric::Eccentric;
use crate::endurance::Endurance;
use crate::fittings::{Nut, NutClass, Turned, Washer};
use crate::model::{room_temperature, ROOM_TEMPERATURE};
use crate::shank::ShankSection;
use crate::shearing::Shearing;
use crate::tightening_method::TighteningMethod;
use crate::yielding::BeyondYield;

/// One type of bolting point. Lengths in mm, stresses in N/mm^2.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fastener {
    pub name: String,
    /// Nominal thread diameter d.
    pub diameter: f64,
    /// Thread pitch P.
    pub pitch: f64,
    pub head_kind: HeadKind,
    pub strength: StrengthClass,
    /// Outside diameter d_W of the head bearing surface.
    pub head_diameter: f64,
    /// Hole diameter d_h of the clamped parts.
    pub hole_diameter: f64,
    /// Length l_1 of the unthreaded shank inside the clamp length.
    pub shank_length: f64,
    /// Sections of the shank from the head downwards, such as a waist or
    /// a centring collar; the plain shank takes the rest of l_1.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shank_sections: Vec<ShankSection>,
    /// Bore d_b of a hollow bolt through head, shank and thread; none for
    /// a solid bolt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bore: Option<f64>,
    /// Diameter d_ha of a chamfer at the hole of the clamped parts under
    /// head and nut; none without chamfer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chamfer: Option<f64>,
    /// Mean friction radius r_a of the interface for a torque about the
    /// bolt axis, (R2/1); none takes (D_A + d_h) / 4.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub friction_radius: Option<f64>,
    /// Nominal length l of the bolt, measured from the head bearing
    /// surface; for a countersunk head the overall length with the head.
    pub bolt_length: f64,
    /// Substitutional outside diameter D_A of the parts at the interface.
    pub outer_diameter: f64,
    /// Every bolt takes its own D_A from the geometry of the joint in
    /// place of `outer_diameter`, see `outer_diameter`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub outer_derived: bool,
    /// Substitutional outside diameter D'_A of the basic solid.
    pub base_diameter: f64,
    /// Young's modulus E_S of the bolt.
    pub modulus_bolt: f64,
    /// Smallest coefficient of friction in the thread, mu_Gmin.
    pub friction_thread: f64,
    /// Smallest coefficient of friction under the head, mu_Kmin.
    pub friction_head: f64,
    /// Tightening factor alpha_A.
    pub tightening_factor: f64,
    /// How the bolt is tightened; none for a tightening factor of one's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tightening_method: Option<TighteningMethod>,
    /// Utilization nu of the yield point during tightening.
    pub utilization: f64,
    /// Tightening beyond the yield point, yield- or angle-controlled; none
    /// for a tightening within the elastic range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beyond_yield: Option<BeyondYield>,
    /// Rolling of the thread and load cycles for the fatigue strength.
    #[serde(default, skip_serializing_if = "Endurance::is_default")]
    pub endurance: Endurance,
    /// How the bolts carry a transverse load after slipping, R12.
    #[serde(default, skip_serializing_if = "Shearing::is_default")]
    pub shearing: Shearing,
    /// Amount of embedding f_Z.
    pub embedding: f64,
    /// The part that the tightening tool turns in a through-bolt joint.
    pub turned: Turned,
    /// Diameter D_St of the bearing surface in the interface of a tapped
    /// thread joint, if it is little larger than d_W. The clamped parts are
    /// then calculated like a through-bolt joint with the mean bearing
    /// diameter d_Wm = (d_W + D_St) / 2.
    pub interface_bearing: Option<f64>,
    /// Counterbore that takes the head into the uppermost body.
    pub counterbore: Option<Counterbore>,
    /// Head and countersink of a countersunk head.
    pub countersunk: Option<Countersunk>,
    /// Nut of a through-bolt joint.
    pub nut: Nut,
    pub washer_head: Option<Washer>,
    pub washer_nut: Option<Washer>,
    /// Eccentric clamping and loading of the bolting points; none for a
    /// concentrically clamped and loaded type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eccentric: Option<Eccentric>,
    /// Fitted bolt: its shank fills the hole, so the shank diameter d_P is
    /// the hole diameter d_h (VDI 2230 Blatt 1, 5.5.6.3, Eq. (219)).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fitted: bool,
    /// The sizes of the standards were taken over. A field that the
    /// standards fill and that differs from them since counts as changed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub standard: bool,
    /// Coefficient of thermal expansion alpha_S of the bolt in 10^-6 / K.
    #[serde(default = "bolt_expansion")]
    pub expansion: f64,
    /// Operating temperature of the bolt in degC.
    #[serde(default = "room_temperature")]
    pub temperature: f64,
    /// Young's modulus E_ST of the bolt at the operating temperature; none
    /// takes the derived value of `Fastener::hot_modulus`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modulus_hot: Option<f64>,
    /// Smallest proof stress R_p0,2/T of the bolt at the operating
    /// temperature; none takes that of `data::hot_strength`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof_stress_hot: Option<f64>,
}

/// Coefficient of thermal expansion of the heat-treated low-alloy
/// tempering steels of VDI 2230 Blatt 1, Table A9, such as 42 CrMo 4, the
/// material of bolts of the classes 8.8 to 12.9.
pub const BOLT_EXPANSION: f64 = 11.5;

fn bolt_expansion() -> f64 {
    BOLT_EXPANSION
}

impl Fastener {
    /// Sets the property class or the material. Where the elastic data differ
    /// from those of the class before, modulus and expansion coefficient of
    /// the bolt become those of its material. Values that the user stated
    /// for the operating temperature belong to the class before and go.
    pub fn set_strength(&mut self, class: StrengthClass) {
        if class == self.strength {
            return;
        }
        let elastic = |class| {
            [
                strength::bolt_modulus(class),
                strength::bolt_expansion(class),
            ]
        };
        let before = elastic(self.strength);
        self.strength = class;
        self.modulus_hot = None;
        self.proof_stress_hot = None;
        if elastic(class) != before {
            self.modulus_bolt = strength::bolt_modulus(class);
            self.expansion = strength::bolt_expansion(class);
        }
    }

    /// E_ST: the own value, or E_S with a decrease after Table A10.
    pub fn hot_modulus(&self) -> f64 {
        self.modulus_hot
            .unwrap_or_else(|| self.derived_hot_modulus())
    }

    /// E_S with the decrease that Table A10 gives for the bolt material or
    /// its kind; E_S itself for a material without one.
    pub fn derived_hot_modulus(&self) -> f64 {
        let row = strength::hot_row(self.strength);
        self.modulus_bolt * row.map_or(1.0, |row| row.ratio(self.temperature))
    }

    /// R_p0,2/T that the standards give for the bolt; none for a temperature
    /// above their range.
    pub fn derived_hot_proof_stress(&self) -> Option<f64> {
        hot_proof_stress(self.strength, self.diameter, self.temperature)
    }

    /// Smallest proof stress of the bolt in service: the own value, that of
    /// the standards, or that at room temperature where neither exists; the
    /// input check then warns.
    pub fn working_proof_stress(&self) -> f64 {
        let cold = strength::proof_stress(self.strength, self.diameter);
        self.proof_stress_hot
            .or(self.derived_hot_proof_stress())
            .unwrap_or(cold)
    }

    /// Share of the shear strength that the bolt keeps in service. The
    /// proof stress stands for it, since the standards list no shear
    /// strength at higher temperatures; the tensile strength falls less.
    pub fn hot_strength_share(&self) -> f64 {
        let cold = strength::proof_stress(self.strength, self.diameter);
        (self.working_proof_stress() / cold).min(1.0)
    }
}

impl Fastener {
    /// Hexagon head bolt M12 of class 8.8 with a nut of class 8.
    pub fn example() -> Fastener {
        Fastener {
            name: "M12".to_string(),
            diameter: 12.0,
            pitch: 1.75,
            head_kind: HeadKind::Hexagon,
            strength: StrengthClass::Class88,
            head_diameter: 16.6,
            hole_diameter: 13.5,
            shank_length: 20.0,
            shank_sections: Vec::new(),
            bore: None,
            chamfer: None,
            friction_radius: None,
            bolt_length: 60.0,
            outer_diameter: 40.0,
            outer_derived: false,
            base_diameter: 40.0,
            modulus_bolt: 205_000.0,
            friction_thread: 0.12,
            friction_head: 0.12,
            tightening_factor: 1.6,
            tightening_method: None,
            utilization: 0.9,
            endurance: Endurance::default(),
            shearing: Shearing::default(),
            beyond_yield: None,
            embedding: 0.011,
            turned: Turned::Head,
            interface_bearing: None,
            counterbore: None,
            countersunk: None,
            nut: Nut {
                class: NutClass::Class8,
                bearing_diameter: 16.6,
            },
            washer_head: None,
            washer_nut: None,
            eccentric: None,
            fitted: false,
            standard: false,
            expansion: BOLT_EXPANSION,
            temperature: ROOM_TEMPERATURE,
            modulus_hot: None,
            proof_stress_hot: None,
        }
    }

    /// Diameter of the unthreaded shank: the nominal diameter d, or the
    /// fitted shank diameter d_P that fills the hole of a fitted bolt.
    pub fn shank_diameter(&self) -> f64 {
        match self.fitted {
            true => self.hole_diameter,
            false => self.diameter,
        }
    }

    /// The washer under the nut; a tapped thread joint has none.
    pub fn nut_washer(&self, kind: JointKind) -> Option<&Washer> {
        self.washer_nut.as_ref().filter(|_| kind.has_nut())
    }

    /// The washers that the bolt clamps.
    pub fn washers(&self, kind: JointKind) -> impl Iterator<Item = &Washer> {
        self.washer_head.iter().chain(self.nut_washer(kind))
    }

    /// Height m of the standard nut of the thread; zero for a diameter
    /// without one.
    pub fn nut_height(&self) -> f64 {
        parts::nut(self.diameter).map_or(0.0, |[_, height]| height)
    }

    /// Whether the pitch is finer than that of the coarse thread.
    pub fn fine_thread(&self) -> bool {
        thread::coarse(self.diameter).is_some_and(|coarse| self.pitch < coarse.pitch)
    }

    /// The part that is turned; without a nut it is the head.
    pub fn turned_part(&self, kind: JointKind) -> Turned {
        if kind.has_nut() {
            self.turned
        } else {
            Turned::Head
        }
    }
}

impl Default for Fastener {
    fn default() -> Fastener {
        Fastener::example()
    }
}
