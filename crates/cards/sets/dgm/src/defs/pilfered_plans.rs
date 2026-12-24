use crate::ids::PILFERED_PLANS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Pilfered Plans: Target player mills two cards. Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PILFERED_PLANS, "Pilfered Plans", "{1}{U}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            Effect::draw(2),
        ]),
    )
}
