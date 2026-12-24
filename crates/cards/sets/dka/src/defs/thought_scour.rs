use crate::ids::THOUGHT_SCOUR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Thought Scour: Target player mills two cards.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THOUGHT_SCOUR, "Thought Scour", "{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            Effect::draw(1),
        ]),
    )
}
