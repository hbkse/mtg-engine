use crate::helpers::*;
use crate::ids::AETHER_SWOOPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};

// Aether Swooper: Flying
// When this creature enters, you get {E}{E} (two energy counters).
// Whenever this creature attacks, you may pay {E}{E}. If you do, create a 1/1 colorless Servo artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHER_SWOOPER,
        "Aether Swooper",
        "{1}{U}",
        &["Vedalken", "Artificer"],
        1,
        2,
    )
    .with_keywords(&[Flying])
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
