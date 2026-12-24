use crate::helpers::*;
use crate::ids::KELDON_WARLORD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Keldon Warlord: Keldon Warlord's power and toughness are each equal to the number of non-Wall creatures you control.
pub fn card() -> CardDefinition {
    let non_walls = || count(creatures_you_control().not_subtype("Wall"));
    CardDefinition::creature(
        KELDON_WARLORD,
        "Keldon Warlord",
        "{2}{R}{R}",
        &["Human", "Barbarian"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: non_walls(),
            toughness: non_walls(),
        },
    ))
}
