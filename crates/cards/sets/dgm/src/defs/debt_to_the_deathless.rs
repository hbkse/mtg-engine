use crate::ids::DEBT_TO_THE_DEATHLESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Debt to the Deathless: Each opponent loses two times X life. You gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        DEBT_TO_THE_DEATHLESS,
        "Debt to the Deathless",
        "{X}{W}{W}{B}{B}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Scaled(Box::new(Amount::X), 2),
            }
            .named("life"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("life"),
            },
        ]),
    )
}
