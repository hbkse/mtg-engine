use crate::helpers::*;
use crate::ids::RAKSHASAS_SECRET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Rakshasa's Secret: Target opponent discards two cards. You mill two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAKSHASAS_SECRET, "Rakshasa's Secret", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            discard_for(2, PlayerRef::Target(0)),
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
        ]),
    )
}
