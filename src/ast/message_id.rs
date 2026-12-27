use can_dbc_pest::{Pair, Rule};

use crate::parser::parse_uint;
use crate::DbcError;

const EXTENDED_ID_FLAG: u32 = 1 << 31;
const MAX_STANDARD_ID: u16 = 0x7FF;
const MAX_EXTENDED_ID: u32 = 0x1FFF_FFFF;
/// ID of `VECTOR__INDEPENDENT_SIG_MSG`. It is usually written with the extended bit flag, but not always.
const INDEPENDENT_SIGNALS_ID: u32 = 1 << 30;

/// CAN id in header of CAN frame.
/// Must be unique in DBC file.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MessageId {
    /// 11 bit standard identifier.
    Standard(u16),
    /// 29 bit extended identifier without the extended bit.
    /// For the raw value of the message id including the bit for extended identifiers use the `raw()` method.
    Extended(u32),
    /// Not a CAN identifier: `VECTOR__INDEPENDENT_SIG_MSG`, a pseudo message with the signals that
    /// do not belong to any message.
    IndependentSignals,
}

impl MessageId {
    /// Raw value of the message id including the bit for extended identifiers
    #[must_use]
    pub fn raw(self) -> u32 {
        match self {
            Self::Standard(id) => u32::from(id),
            Self::Extended(id) => id | EXTENDED_ID_FLAG,
            Self::IndependentSignals => INDEPENDENT_SIGNALS_ID | EXTENDED_ID_FLAG,
        }
    }
}

impl TryFrom<u64> for MessageId {
    type Error = DbcError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        u32::try_from(value)
            .map_err(|_| DbcError::MessageIdOutOfRange(value))?
            .try_into()
    }
}

impl TryFrom<u32> for MessageId {
    type Error = DbcError;

    /// Create `MessageId` from u32 value including the extended bit flag
    ///
    /// If bit 31 is set, creates an Extended `MessageId` with bits 0-28.
    /// Some DBC files do not set it for extended identifiers, so all values over 11 bits are
    /// Extended too. Without bit 31, values over 29 bits are out of range.
    ///
    /// `0x4000_0000` is `IndependentSignals`, with or without bit 31.
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if value & !EXTENDED_ID_FLAG == INDEPENDENT_SIGNALS_ID {
            return Ok(Self::IndependentSignals);
        }
        if value & EXTENDED_ID_FLAG != 0 {
            return Ok(Self::Extended(value & MAX_EXTENDED_ID));
        }
        match u16::try_from(value) {
            Ok(id) if id <= MAX_STANDARD_ID => Ok(Self::Standard(id)),
            _ if value <= MAX_EXTENDED_ID => Ok(Self::Extended(value)),
            _ => Err(DbcError::MessageIdOutOfRange(value.into())),
        }
    }
}

impl TryFrom<Pair<'_, Rule>> for MessageId {
    type Error = DbcError;

    fn try_from(value: Pair<'_, Rule>) -> Result<Self, Self::Error> {
        Self::try_from(parse_uint(&value)?)
    }
}

#[cfg(test)]
mod tests {
    use can_dbc_pest::Rule;

    use crate::test_helpers::*;
    use crate::{DbcError, MessageId};

    #[test]
    #[expect(clippy::unreadable_literal)]
    fn extended_message_id_raw() {
        let id = MessageId::Extended(2);
        assert_eq!(id.raw(), 2 | 1 << 31);

        // test with all 29 bits set
        let id = MessageId::Extended(0x1FFF_FFFF);
        assert_eq!(id.raw(), 0b10011111_11111111_11111111_11111111);
    }

    #[test]
    fn standard_message_id_raw() {
        let id = MessageId::Standard(2);
        assert_eq!(id.raw(), 2);
    }

    #[test]
    fn try_from_u32_standard() {
        let id = MessageId::try_from(500u32).unwrap();
        assert_eq!(id, MessageId::Standard(500));
    }

    #[test]
    fn try_from_u32_extended() {
        let id = MessageId::try_from(2u32 | (1 << 31)).unwrap();
        assert_eq!(id, MessageId::Extended(2));
    }

    #[test]
    fn try_from_u32_without_extended_flag() {
        assert_eq!(
            MessageId::try_from(0x7FF_u32),
            Ok(MessageId::Standard(0x7FF))
        );
        assert_eq!(
            MessageId::try_from(0x800_u32),
            Ok(MessageId::Extended(0x800))
        );
        assert_eq!(
            MessageId::try_from(0x1FFF_FFFF_u32),
            Ok(MessageId::Extended(0x1FFF_FFFF))
        );
        assert_eq!(
            MessageId::try_from(0x2000_0000_u32),
            Err(DbcError::MessageIdOutOfRange(0x2000_0000))
        );
    }

    #[test]
    fn independent_signals_are_not_message_zero() {
        for id in [0x4000_0000_u32, 0xC000_0000] {
            let id = MessageId::try_from(id).unwrap();
            assert_eq!(id, MessageId::IndependentSignals);
            assert_eq!(id.raw(), 0xC000_0000);
        }
        assert_eq!(MessageId::try_from(0_u32), Ok(MessageId::Standard(0)));
        assert_eq!(
            MessageId::try_from(0x8000_0000_u32),
            Ok(MessageId::Extended(0))
        );
    }

    #[test]
    fn try_from_u64_standard() {
        let id = MessageId::try_from(500u64).unwrap();
        assert_eq!(id, MessageId::Standard(500));
    }

    #[test]
    fn try_from_u64_extended() {
        let id = MessageId::try_from(2u64 | (1 << 31)).unwrap();
        assert_eq!(id, MessageId::Extended(2));
    }

    #[test]
    fn standard_message_id_test() {
        let val = test_into::<MessageId>("2", Rule::message_id);
        assert_eq!(val, MessageId::Standard(2));
    }

    #[test]
    fn extended_low_message_id_test() {
        let s = (2u32 | 1 << 31).to_string();
        let val = test_into::<MessageId>(&s, Rule::message_id);
        assert_eq!(val, MessageId::Extended(2));
    }

    #[test]
    fn extended_message_id_test() {
        let s = (0x1FFF_FFFF_u32 | 1 << 31).to_string();
        let val = test_into::<MessageId>(&s, Rule::message_id);
        assert_eq!(val, MessageId::Extended(0x1FFF_FFFF));
    }

    #[test]
    fn extended_message_id_test_max_29bit() {
        let s = u32::MAX.to_string();
        let val = test_into::<MessageId>(&s, Rule::message_id);
        assert_eq!(val, MessageId::Extended(0x1FFF_FFFF));
    }
}
