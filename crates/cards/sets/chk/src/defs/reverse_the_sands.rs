use crate::ids::REVERSE_THE_SANDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Reverse the Sands: Redistribute any number of players' life totals. (Each of those players gets one life total back.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REVERSE_THE_SANDS, "Reverse the Sands", "{6}{W}{W}")
        // Rules 119.7-8: with two players, redistributing their life totals is
        // leaving them as they are or swapping them, and neither happens to a player
        // who couldn't gain or lose the difference.
        .spell(
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ExchangeLifeTotals {
                    a: PlayerRef::Controller,
                    b: PlayerRef::EachOpponent,
                }),
            },
        )
}
