use crate::ids::GETHS_GRIMOIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Geth's Grimoire: Whenever an opponent discards a card, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GETHS_GRIMOIRE, "Geth's Grimoire", "{4}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::triggered(
                Trigger::discards(Who::Opponent),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            )
            .with_text("Whenever an opponent discards a card, you may draw a card."),
        )
}
