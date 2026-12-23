//! Use cases, and the ports through which they meet the outside world.
//!
//! One file per use case, implementing an inbound port and calling outbound
//! ports. Depends on `domain` only.

pub mod ports;
