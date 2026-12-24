use crate::helpers::*;
use crate::ids::COLLECTIVE_DRONE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::Predicate;

// Collective Drone: Collective Drone's power is equal to the number of artifact creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLLECTIVE_DRONE,
        "Collective Drone",
        "{1}{B}",
        &["Borg"],
        0,
        2,
    )
    .also_type(CardType::Artifact)
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability (it counts itself).
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control().with(Predicate::Type(vec![CardType::Artifact]))),
            toughness: Amount::Fixed(2),
        },
    ))
}
