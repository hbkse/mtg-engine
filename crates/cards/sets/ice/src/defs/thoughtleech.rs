use crate::ids::THOUGHTLEECH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thoughtleech: Whenever an Island an opponent controls becomes tapped, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THOUGHTLEECH, "Thoughtleech", "{G}{G}").with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(
                ObjectFilter::permanent()
                    .subtype("Island")
                    .opponent_controls(),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever an Island an opponent controls becomes tapped, you may gain 1 life."),
    )
}
