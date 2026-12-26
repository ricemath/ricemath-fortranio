//! Digital DATCOM: write and check the input deck, and read the output tables. No aerodynamics is calculated.
//!
//! The input is a list of cases of namelist groups (`$FLTCON ... $`), control cards and NACA cards, see
//! [`DatcomDeck`]. The output is the text for a printer; [`DatcomOutput`] reads the tables of it. The rules are in
//! `spec/datcom.md`.

mod schema;

pub mod input;
pub mod output;

pub use input::{Card, Control, DatcomDeck, Finding, Group, Item, Value, Var};
pub use output::{Cell, Condition, DatcomOutput, Page, Series, Table, UnknownPage};
