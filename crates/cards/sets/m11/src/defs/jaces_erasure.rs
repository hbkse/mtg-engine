use crate::ids::JACES_ERASURE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Jace's Erasure: Whenever you draw a card, you may have target player mill a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(JACES_ERASURE, "Jace's Erasure", "{1}{U}").with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![TargetSpec::player()],
            Effect::Optional {
                effect: Box::new(Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                }),
            },
        )
        .with_text("Whenever you draw a card, you may have target player mill a card."),
    )
}
