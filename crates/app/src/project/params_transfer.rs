//! The Transfer operation's file mirror (#4599 part b2, declared at v104): the hand-off's
//! numbers as plain keys (mm, rpm, degrees). No older file names the `transfer` tag; a file
//! that holds one says v104 (`sub_spindle_wire`), and an older reader refuses it by its version
//! before it could drop the operation. The optional `part_off` object (b3, also v104) holds the
//! owned cut in the Part operation's own keys; a
//! transfer without a cut writes no key, so a b2 file reads and writes the same bytes.
//! Provenance: our own file format (`project/mod.rs`); the names are ours.

use serde::{Deserialize, Serialize};

use super::{HeightDto, PartKeptDto, PathPicksDto};
use crate::operation::{OpParams, PartOffCut, TransferOp};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TransferDto {
    pub to_setup: String,
    pub sync_rpm: f64,
    /// Absent: phase sync off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase_deg: Option<f64>,
    pub pickoff_z: f64,
    pub grip_length: f64,
    pub withdraw_z: f64,
    /// The optional steps of the sequence; absent is a step not taken.
    #[serde(default)]
    pub seat_check: bool,
    #[serde(default)]
    pub sever_check: bool,
    #[serde(default)]
    pub unload: bool,
    /// The owned part-off cut (b3); absent: the transfer states no cut.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_off: Option<PartOffDto>,
}

/// The owned part-off cut, in the keys of the Part operation's file mirror (the bar-feeder
/// signals and the probe ask are not part of the cut).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PartOffDto {
    pub tolerance: f64,
    pub clearance_z: HeightDto,
    pub top_z: HeightDto,
    pub bottom_z: HeightDto,
    pub stepdown: f64,
    pub feed: f64,
    pub plunge_feed: f64,
    /// The piece kept (#3469); absent is the cut-off piece.
    #[serde(default, skip_serializing_if = "PartKeptDto::is_default")]
    pub kept: PartKeptDto,
    /// The back stock (mm) the kerf stands off the plane; absent is 0.
    #[serde(default, skip_serializing_if = "super::part_kerf_dto::no_back_stock")]
    pub back_stock: f64,
    #[serde(default, skip_serializing_if = "PathPicksDto::is_empty")]
    pub picks: PathPicksDto,
}

impl PartOffDto {
    fn from_cut(c: &PartOffCut) -> Self {
        let (kept, back_stock) = super::part_kerf_dto::kerf_dto(c.kerf);
        Self {
            tolerance: c.tolerance,
            clearance_z: c.clearance_z.into(),
            top_z: c.top_z.into(),
            bottom_z: c.bottom_z.into(),
            stepdown: c.stepdown,
            feed: c.feed,
            plunge_feed: c.plunge_feed,
            kept,
            back_stock,
            picks: PathPicksDto::from_picks(&c.picks),
        }
    }

    fn to_cut(&self) -> PartOffCut {
        PartOffCut {
            tolerance: self.tolerance,
            clearance_z: self.clearance_z.into(),
            top_z: self.top_z.into(),
            bottom_z: self.bottom_z.into(),
            stepdown: self.stepdown,
            feed: self.feed,
            plunge_feed: self.plunge_feed,
            kerf: super::part_kerf_dto::kerf_of(self.kept, self.back_stock),
            picks: self.picks.to_picks(),
        }
    }
}

impl TransferDto {
    pub(super) fn from_op(t: &TransferOp) -> Self {
        Self {
            to_setup: t.to_setup.clone(),
            sync_rpm: t.sync_rpm,
            phase_deg: t.phase_deg,
            pickoff_z: t.pickoff_z,
            grip_length: t.grip_length,
            withdraw_z: t.withdraw_z,
            seat_check: t.seat_check,
            sever_check: t.sever_check,
            unload: t.unload,
            part_off: t.part_off.as_ref().map(PartOffDto::from_cut),
        }
    }

    pub(super) fn to_params(&self) -> OpParams {
        OpParams::Transfer(TransferOp {
            to_setup: self.to_setup.clone(),
            sync_rpm: self.sync_rpm,
            phase_deg: self.phase_deg,
            pickoff_z: self.pickoff_z,
            grip_length: self.grip_length,
            withdraw_z: self.withdraw_z,
            seat_check: self.seat_check,
            sever_check: self.sever_check,
            unload: self.unload,
            part_off: self.part_off.as_ref().map(PartOffDto::to_cut),
        })
    }
}
