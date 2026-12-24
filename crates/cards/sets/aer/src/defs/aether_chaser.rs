use crate::helpers::*;
use crate::ids::AETHER_CHASER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};

// Aether Chaser: First strike
// When this creature enters, you get {E}{E} (two energy counters).
// Whenever this creature attacks, you may pay {E}{E}. If you do, create a 1/1 colorless Servo artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHER_CHASER,
        "Aether Chaser",
        "{1}{R}",
        &["Human", "Artificer"],
        2,
        1,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
            .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy {
                    amount: Amount::Fixed(2),
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("aer", token_ids::SERVO),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {E}{E}. If you do, create a 1/1 colorless Servo artifact creature token."),
    )
}
