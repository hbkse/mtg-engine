use crate::ids::PLAN_FOR_ALL_OUTCOMES;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Plan for All Outcomes: When this enchantment enters, the owner of up to one other target nonland permanent puts it on their choice of the top or bottom of their library. Whenever you cast your first noncreature spell each turn, empower Jace 1. (Put a loyalty counter on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PLAN_FOR_ALL_OUTCOMES, "Plan for All Outcomes", "{3}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::permanent().not_type(CardType::Land))
                    .other()
                    .optional()],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::OwnerChooses,
                },
            )
            .with_text("When this enchantment enters, the owner of up to one other target nonland permanent puts it on their choice of the top or bottom of their library."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::You, ObjectFilter::spell().not_type(CardType::Creature), 1),
                vec![],
                Effect::empower_jace(1),
            )
            .with_text("Whenever you cast your first noncreature spell each turn, empower Jace 1."),
        )
}
