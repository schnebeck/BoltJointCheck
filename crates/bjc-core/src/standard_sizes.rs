// BoltJointCheck - crates/bjc-core/src/standard_sizes.rs
// Sizes of a fastener type from the standards.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::assembly::HeadKind;
use crate::countersunk::Countersunk;
use crate::data::fastener as sizes;
use crate::data::parts;
use crate::fastener::Fastener;
use crate::fittings::Washer;

impl Fastener {
    /// Bearing diameter d_W and clearance hole d_h of the standards for the
    /// nominal diameter and the head of this type. A countersunk head has
    /// the substitutional d_W of its standard countersink.
    pub fn standard_sizes(&self) -> Option<(f64, f64)> {
        let hole = sizes::hole_medium(self.diameter)?;
        let bearing = match self.head_kind {
            HeadKind::Countersunk => {
                let head = Countersunk::standard(self.diameter)?;
                head.cone(hole).bearing_diameter()
            }
            kind => sizes::bearing_diameter(kind, self.diameter)?,
        };
        Some((bearing, hole))
    }

    /// Takes d_W and d_h and the sizes of nut and washers from the standards;
    /// a countersunk head takes head and countersink as well and bears
    /// without washer and counterbore. Without a table entry for the
    /// diameter nothing changes and the result is false.
    pub fn apply_standard_sizes(&mut self) -> bool {
        let Some((bearing, hole)) = self.standard_sizes() else {
            return false;
        };
        self.head_diameter = bearing;
        self.hole_diameter = hole;
        self.standard = true;
        if self.head_kind == HeadKind::Countersunk {
            self.countersunk = Countersunk::standard(self.diameter);
            self.counterbore = None;
            self.washer_head = None;
        }
        self.apply_standard_fittings();
        true
    }

    /// The type as `apply_standard_sizes` would leave it; none without a
    /// table entry for its diameter and head.
    pub fn with_standard_sizes(&self) -> Option<Fastener> {
        let mut twin = self.clone();
        twin.apply_standard_sizes().then_some(twin)
    }

    /// Takes the sizes of nut and washers for the nominal diameter from the
    /// standards. Parts without a table entry keep their sizes.
    pub fn apply_standard_fittings(&mut self) {
        let d = self.diameter;
        if let Some([bearing, _]) = parts::nut(d) {
            self.nut.bearing_diameter = bearing;
        }
        if parts::washer(d).is_none() {
            return;
        }
        for washer in self.washer_head.iter_mut().chain(&mut self.washer_nut) {
            *washer = Washer {
                limit_pressure_hot: washer.limit_pressure_hot,
                ..Washer::for_size(d, washer.limit_pressure)
            };
        }
    }
}
