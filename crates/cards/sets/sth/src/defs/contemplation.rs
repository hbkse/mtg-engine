use crate::ids::CONTEMPLATION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Contemplation: Whenever you cast a spell, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CONTEMPLATION, "Contemplation", "{1}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you cast a spell, you gain 1 life."),
    )
}
