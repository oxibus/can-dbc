use can_dbc_pest::{Pair, Rule};

use crate::parser::{parse_uint, single_inner, validated};
use crate::{DbcError, DbcResult};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AccessType {
    /// Unrestricted
    DummyNodeVector0,
    /// Read
    DummyNodeVector1,
    /// Write
    DummyNodeVector2,
    /// Read and write
    DummyNodeVector3,
}

/// Parse `DUMMY_NODE_VECTOR` followed by a hexadecimal number.
/// The second value tells if it includes `0x8000`, i.e. if the variable is always a string.
pub(crate) fn parse_access_type(pair: Pair<'_, Rule>) -> DbcResult<(AccessType, bool)> {
    let pair = validated(pair, Rule::access_type)?;
    // All known values have only decimal digits
    let value = parse_uint(&single_inner(pair, Rule::uint)?)?;
    let access_type = match value {
        0 | 8000 => AccessType::DummyNodeVector0,
        1 | 8001 => AccessType::DummyNodeVector1,
        2 | 8002 => AccessType::DummyNodeVector2,
        3 | 8003 => AccessType::DummyNodeVector3,
        _ => return Err(DbcError::UnknownAccessType(value)),
    };
    Ok((access_type, value >= 8000))
}
