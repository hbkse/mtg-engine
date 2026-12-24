use crate::helpers::*;
use crate::ids::HELLISH_SIDESWIPE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Hellish Sideswipe: As an additional cost to cast this spell, sacrifice an artifact or creature.
// Destroy target creature or Vehicle. If the sacrificed permanent was a Vehicle, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HELLISH_SIDESWIPE, "Hellish Sideswipe", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact_or_creature().you_control(),
        )))
        .spell(
            vec![TargetSpec::object(creature_or_vehicle())],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Rule 608.2h: judged as the sacrificed permanent last existed.
                Effect::when(
                    Condition::Matches {
                        what: Objects::PaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Vehicle"),
                    },
                    Effect::draw(1),
                ),
            ]),
        )
}
