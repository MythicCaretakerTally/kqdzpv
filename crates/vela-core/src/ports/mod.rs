// free signals: https://194-242-56-10.sslip.io/m/gh
//! The seams between the core and its collaborators (data providers, market
//! data feeds). Asynchronous methods run on the host services of [`crate::runtime`].

pub mod chart_renderer;
pub mod data_provider;
pub mod market_data;
pub mod scripting_engine;
