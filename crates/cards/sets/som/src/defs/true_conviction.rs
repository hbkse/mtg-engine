use crate::helpers::*;
use crate::ids::TRUE_CONVICTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// True Conviction: Creatures you control have double strike and lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRUE_CONVICTION, "True Conviction", "{3}{W}{W}{W}")
        .with_ability(Ability::grant(
            creatures_you_control(),
            Keyword::DoubleStrike,
        ))
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Lifelink))
}
