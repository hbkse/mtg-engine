use crate::ids::MARK_OF_FURY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Mark of Fury: Enchant creature
// Enchanted creature has haste.
// At the beginning of the end step, return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MARK_OF_FURY,
        "Mark of Fury",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("At the beginning of the end step, return this Aura to its owner's hand."),
    )
}
