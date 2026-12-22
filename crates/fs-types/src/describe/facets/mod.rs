//! The facets: shared parents a kind extends to get a bundle of function sets and guarantees (CUT-object-facets D1-D5).
//!
//! Pattern: Composite of function sets + Template Method over the `extends` graph – a facet joins sets and restricts; a kind names the
//! facets it extends and `Facets::resolve` returns the union, or refuses the kind when a joined set is forbidden by another facet.
//! Deviation: none. The data is ONE file (`data/facets.toml`); this module only reads and resolves it, the host and the blueprint ask it.

mod problem;
mod read;
mod resolve;
mod resolved;
mod sheet;
mod shipped;

pub use problem::FacetProblem;
pub use resolved::ResolvedFacets;
pub use sheet::{FacetSheet, SetRef};
pub use shipped::Facets;
