use crate::ids::ASSAULT_DRONE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Assault Drone: Artifact creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASSAULT_DRONE, "Assault Drone", "{3}{B}", &["Borg"], 2, 4)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature()
                .you_control()
                .with(Predicate::Type(vec![CardType::Artifact])),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        }))
}
