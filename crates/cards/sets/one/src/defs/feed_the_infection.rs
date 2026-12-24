use crate::helpers::*;
use crate::ids::FEED_THE_INFECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Feed the Infection: You draw three cards and you lose 3 life.
// Corrupted — Each opponent who has three or more poison counters loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FEED_THE_INFECTION, "Feed the Infection", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
            lose(3, PlayerRef::Controller),
            // Per opponent (rule 122.1f).
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::poison_counters(PlayerRef::ThatPlayer),
                        n: 3,
                    },
                    lose(3, PlayerRef::ThatPlayer),
                )),
            },
        ]),
    )
}
