use crate::helpers::*;
use crate::ids::TOM_PARIS_RISK_TAKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Tom Paris, Risk-Taker: Seek out — Whenever you draw your second card each turn, creatures you control gain flying, double strike, vigilance, and haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOM_PARIS_RISK_TAKER,
        "Tom Paris, Risk-Taker",
        "{4}{U}{R}",
        &["Human", "Pilot"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::seq(
                [
                    Keyword::Flying,
                    Keyword::DoubleStrike,
                    Keyword::Vigilance,
                    Keyword::Haste,
                ]
                .into_iter()
                .map(|k| Effect::gain_keyword(Objects::Matching(creatures_you_control()), k))
                .collect(),
            ),
        )
        .with_text("Seek out — Whenever you draw your second card each turn, creatures you control gain flying, double strike, vigilance, and haste until end of turn."),
    )
}
