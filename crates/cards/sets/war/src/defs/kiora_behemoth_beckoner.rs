use crate::helpers::*;
use crate::ids::KIORA_BEHEMOTH_BECKONER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kiora, Behemoth Beckoner: Whenever a creature you control with power 4 or greater enters, draw a card.
// −1: Untap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        KIORA_BEHEMOTH_BECKONER,
        "Kiora, Behemoth Beckoner",
        "{2}{G/U}",
        "Kiora",
        7,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().min_power(4)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control with power 4 or greater enters, draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("−1: Untap target permanent."),
    )
}
