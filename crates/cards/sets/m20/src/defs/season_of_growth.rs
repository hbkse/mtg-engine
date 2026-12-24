use crate::helpers::*;
use crate::ids::SEASON_OF_GROWTH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Season of Growth: Whenever a creature you control enters, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// Whenever you cast a spell that targets a creature you control, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SEASON_OF_GROWTH, "Season of Growth", "{1}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![],
                Effect::scry(1),
            )
            .with_text("Whenever a creature you control enters, scry 1."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().targeting(creatures_you_control())),
                vec![],
                Effect::draw(1),
            )
            .with_text(
                "Whenever you cast a spell that targets a creature you control, draw a card.",
            ),
        )
}
