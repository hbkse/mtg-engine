use crate::ids::REFUTE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Refute: Counter target spell. Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REFUTE, "Refute", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::draw(1),
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(mtg_engine_core::effect::Amount::Fixed(1)),
            },
        ]),
    )
}
