use crate::ids::WALKING_SARCOPHAGUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::target::ObjectFilter;

// Walking Sarcophagus: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Max speed — This creature gets +1/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALKING_SARCOPHAGUS,
        "Walking Sarcophagus",
        "{2}",
        &["Zombie", "Cat"],
        2,
        1,
    )
    .also_type(Artifact)
    .with_ability(Ability::start_your_engines())
    .with_ability(Ability::max_speed(Ability::anthem(
        ObjectFilter::attached_self(),
        1,
        2,
    )))
}
