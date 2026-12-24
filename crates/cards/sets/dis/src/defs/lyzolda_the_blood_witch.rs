use crate::helpers::*;
use crate::ids::LYZOLDA_THE_BLOOD_WITCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Lyzolda, the Blood Witch: {2}, Sacrifice a creature: Lyzolda deals 2 damage to any target if the sacrificed creature was red. Draw a card if the sacrificed creature was black.
pub fn card() -> CardDefinition {
    // The sacrificed creature as it last existed (608.2h).
    let was = |color: Color| Condition::Matches {
        what: Objects::PaidForCost,
        filter: ObjectFilter::in_zone(FilterZone::Any).color(color),
    };
    CardDefinition::creature(
        LYZOLDA_THE_BLOOD_WITCH,
        "Lyzolda, the Blood Witch",
        "{1}{B}{R}",
        &["Human", "Cleric"],
        3,
        1,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
            ],
            // The target is chosen even if the creature isn't red.
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::when(was(Color::Red), Effect::damage(2, 0)),
                Effect::when(was(Color::Black), Effect::draw(1)),
            ]),
        )
        .with_text("{2}, Sacrifice a creature: Lyzolda deals 2 damage to any target if the sacrificed creature was red. Draw a card if the sacrificed creature was black."),
    )
}
