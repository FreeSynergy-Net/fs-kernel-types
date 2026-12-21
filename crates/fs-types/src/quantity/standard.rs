//! `Dimensions::standard`: the dimensions this crate ships, read from `data/dimensions.toml`.
//!
//! Pattern: Registry of defaults as DATA - the rows are parsed once at the composition root against a [`UnitTable`]; a host
//! adds or replaces dimensions by loading rows of its own through [`Dimensions::from_toml`]. Nothing here branches on a
//! dimension. The one `match` maps the word of a rounding to its mode (a closed set of the data format).

use super::{Dimension, Dimensions, QuantityProblem, ScaleName, UnitTable};
use crate::{CheckedName, DimensionName, Rounding, UcumCode};

const DATA: &str = include_str!("../../data/dimensions.toml");

/// The mode a rounding word of the data names.
fn rounding(word: &str) -> Result<Rounding, QuantityProblem> {
    match word {
        "down" => Ok(Rounding::Down),
        "up" => Ok(Rounding::Up),
        "floor" => Ok(Rounding::Floor),
        "ceiling" => Ok(Rounding::Ceiling),
        "half-up" => Ok(Rounding::HalfUp),
        "half-even" => Ok(Rounding::HalfEven),
        _ => Err(QuantityProblem::BadCatalog),
    }
}

fn text<'a>(row: &'a toml::Table, key: &str) -> Result<&'a str, QuantityProblem> {
    row.get(key)
        .and_then(toml::Value::as_str)
        .ok_or(QuantityProblem::BadCatalog)
}

impl Dimensions {
    /// The dimensions this crate ships (`data/dimensions.toml`: `number`, `mass`, `length`, `volume`, `time`,
    /// `temperature`), their factors asked from `table`. Call it once at the composition root.
    ///
    /// # Errors
    /// The problems of [`Dimensions::from_toml`] (a test of this crate proves the shipped data is not refused).
    pub fn standard(table: &dyn UnitTable) -> Result<Self, QuantityProblem> {
        Self::from_toml(DATA, table)
    }

    /// The registry of a TOML text of `[[dimension]]` rows (`name`, `scale`, `rounding`, `units`).
    ///
    /// # Errors
    /// [`QuantityProblem::BadCatalog`] for unreadable data, an unknown scale or rounding word; the problems of
    /// [`Dimension::from_table`] (an unknown unit, a unit of another property) and [`Dimensions::insert`] (a name twice).
    pub fn from_toml(data: &str, table: &dyn UnitTable) -> Result<Self, QuantityProblem> {
        let root: toml::Table = data.parse().map_err(|_| QuantityProblem::BadCatalog)?;
        let rows = root
            .get("dimension")
            .and_then(toml::Value::as_array)
            .ok_or(QuantityProblem::BadCatalog)?;
        let mut all = Self::new();
        for row in rows {
            let row = row.as_table().ok_or(QuantityProblem::BadCatalog)?;
            let name = DimensionName::parse(text(row, "name")?)?;
            let scale = ScaleName::parse(text(row, "scale")?)
                .map_err(|_| QuantityProblem::BadCatalog)?;
            let units = row
                .get("units")
                .and_then(toml::Value::as_array)
                .ok_or(QuantityProblem::BadCatalog)?
                .iter()
                .map(|unit| {
                    let code = unit.as_str().ok_or(QuantityProblem::BadCatalog)?;
                    Ok(UcumCode::parse(code)?)
                })
                .collect::<Result<Vec<_>, QuantityProblem>>()?;
            all.insert(Dimension::from_table(
                name,
                scale,
                rounding(text(row, "rounding")?)?,
                &units,
                table,
            )?)?;
        }
        Ok(all)
    }
}
