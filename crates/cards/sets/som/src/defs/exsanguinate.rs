use crate::ids::EXSANGUINATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Exsanguinate: Each opponent loses X life. You gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXSANGUINATE, "Exsanguinate", "{X}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::X,
            }
            .named("life"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("life"),
            },
        ]),
    )
}
