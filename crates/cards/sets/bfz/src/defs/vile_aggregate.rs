use crate::helpers::*;
use crate::ids::VILE_AGGREGATE;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Vile Aggregate: Devoid (This card has no color.)
// Vile Aggregate's power is equal to the number of colorless creatures you control.
// Trample
// Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card of their library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILE_AGGREGATE,
        "Vile Aggregate",
        "{2}{R}",
        &["Eldrazi", "Drone"],
        0,
        5,
    )
    .devoid()
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control().colorless()),
            toughness: Amount::Fixed(5),
        },
    ))
    .with_keywords(&[Trample])
    .with_ability(Ability::ingest())
}
