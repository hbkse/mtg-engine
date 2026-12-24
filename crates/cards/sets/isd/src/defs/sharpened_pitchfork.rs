use crate::ids::SHARPENED_PITCHFORK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Sharpened Pitchfork: Equipped creature has first strike.
// As long as equipped creature is a Human, it gets +1/+1.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SHARPENED_PITCHFORK, "Sharpened Pitchfork", "{2}", "{1}")
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::FirstStrike,
        ))
        .with_ability(Ability::anthem(
            ObjectFilter::attached().subtype("Human"),
            1,
            1,
        ))
}
