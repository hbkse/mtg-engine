use crate::helpers::*;
use crate::ids::FERAL_RIDGEWOLF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Feral Ridgewolf: Trample
// {1}{R}: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FERAL_RIDGEWOLF,
        "Feral Ridgewolf",
        "{2}{R}",
        &["Wolf"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(2, 0))
            .with_text("{1}{R}: This creature gets +2/+0 until end of turn."),
    )
}
