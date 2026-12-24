use crate::helpers::*;
use crate::ids::BATTLE_SQUADRON;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Battle Squadron: Flying
// Battle Squadron's power and toughness are each equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLE_SQUADRON,
        "Battle Squadron",
        "{3}{R}{R}",
        &["Goblin"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Flying])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: count(creatures_you_control()),
        },
    ))
}
