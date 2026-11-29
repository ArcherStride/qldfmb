// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Typed state: a serde struct as the graph state ([`TypedGraph`]), derived with
//! `#[derive(State)]`.

pub use crate::internal::typed::{Compiled, Route, State, TypedGraph, state_of, update_of};
pub use quantum_agent_derive::State;
