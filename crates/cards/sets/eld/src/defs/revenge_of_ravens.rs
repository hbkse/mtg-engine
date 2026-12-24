use crate::ids::REVENGE_OF_RAVENS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Revenge of Ravens: Whenever a creature attacks you or a planeswalker you control, that creature's controller loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REVENGE_OF_RAVENS, "Revenge of Ravens", "{3}{B}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().attacking_you_or_your_planeswalker()),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::ControllerOf(That::Triggering),
                    amount: Amount::Fixed(1),
                },
                Effect::gain_life(1),
            ]),
        )
        .with_text("Whenever a creature attacks you or a planeswalker you control, that creature's controller loses 1 life and you gain 1 life."),
    )
}
