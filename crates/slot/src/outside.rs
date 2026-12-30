//! slot_modded (from keeponjammin/slot-pico, without its PICO-8): what slot
//! hands the device to, a program of its own, which slot waits for, stopped on
//! the seated cart, and ejects the cart after.

use std::path::PathBuf;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Outside {
    /// A PortMaster port: its script in `Games/PORTS`, and what else to set
    /// in its environment.
    Port(PathBuf, Vec<(String, String)>),
}
