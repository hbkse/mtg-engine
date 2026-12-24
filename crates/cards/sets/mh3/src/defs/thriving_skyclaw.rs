use crate::helpers::*;
use crate::ids::THRIVING_SKYCLAW;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};

// Thriving Skyclaw: Flying
// When this creature enters, you get {E}{E}{E} (three energy counters).
// Whenever this creature attacks, you may pay {E}{E}{E}. If you do, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRIVING_SKYCLAW,
        "Thriving Skyclaw",
        "{2}{R}{R}",
        &["Cat", "Dragon"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 3))
            .with_text("When this creature enters, you get {E}{E}{E} (three energy counters)."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy {
                    amount: Amount::Fixed(3),
                },
                then: Some(Box::new(plus_one_counter(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {E}{E}{E}. If you do, put a +1/+1 counter on it."),
    )
}
