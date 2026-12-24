use crate::ids::LIFETAP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Lifetap: Whenever a Forest an opponent controls becomes tapped, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIFETAP, "Lifetap", "{U}{U}").with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(
                ObjectFilter::permanent()
                    .subtype("Forest")
                    .opponent_controls(),
            ),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever a Forest an opponent controls becomes tapped, you gain 1 life."),
    )
}
