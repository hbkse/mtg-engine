use crate::ids::SANCTIMONY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sanctimony: Whenever an opponent taps a Mountain for mana, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SANCTIMONY, "Sanctimony", "{1}{W}").with_ability(
        // Rule 605.1b: it adds no mana, so it uses the stack.
        Ability::triggered(
            Trigger::TappedForMana(
                ObjectFilter::permanent()
                    .subtype("Mountain")
                    .opponent_controls(),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever an opponent taps a Mountain for mana, you may gain 1 life."),
    )
}
