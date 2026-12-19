// BoltJointCheck - crates/bjc-app/src/bolt_loads.rs
// Axial load of every bolt from the confirmed calculation, for the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The values come from the method of the load distribution that is
//! chosen: the axial force F_A of rigid body mechanics, or the additional
//! bolt force F_SA of the finite element calculation. Both count tension
//! as positive and follow the order of `Joint::bolts`.

use bjc_core::calc::rigid;

use crate::session::Session;

#[derive(Debug, Clone, PartialEq)]
pub struct BoltLoads {
    /// Key of the symbol of the quantity.
    pub symbol: &'static str,
    /// One value in N for every bolt, tension positive.
    pub values: Vec<f64>,
}

/// The loads of the bolts of the confirmed input; nothing before the
/// confirmation, while the finite element calculation runs or after a
/// calculation without a result.
pub fn of(session: &Session) -> Option<BoltLoads> {
    if !session.is_confirmed() {
        return None;
    }
    let loads = if session.fem.enabled {
        let analysis = session.fem.analysis()?;
        BoltLoads {
            symbol: "col.fem_added",
            values: analysis.bolts.iter().map(|bolt| bolt.added).collect(),
        }
    } else {
        let (_, bolts) = rigid::distribute(&session.joint).ok()?;
        BoltLoads {
            symbol: "col.axial",
            values: bolts.iter().map(|bolt| bolt.axial).collect(),
        }
    };
    let count = session.joint.bolts().len();
    (loads.values.len() == count && count > 0).then_some(loads)
}
