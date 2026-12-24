use crate::ids::FORGET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Forget: Target player discards two cards, then draws as many cards as they discarded this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORGET, "Forget", "{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::Fixed(2)),
            }
            .named("discarded"),
            // Rule 608.2c: the cards discarded this way.
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::named("discarded"),
            },
        ]),
    )
}
