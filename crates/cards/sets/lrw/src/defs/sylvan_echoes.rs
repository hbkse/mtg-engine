use crate::ids::SYLVAN_ECHOES;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sylvan Echoes: Whenever you clash and win, you may draw a card. (This
// ability triggers after the clash ends.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SYLVAN_ECHOES, "Sylvan Echoes", "{G}").with_ability(
        Ability::triggered(
            Trigger::clashes(Who::You, true),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever you clash and win, you may draw a card."),
    )
}
