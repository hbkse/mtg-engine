use crate::helpers::*;
use crate::ids::THRIVING_RHINO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};

// Thriving Rhino: When this creature enters, you get {E}{E} (two energy counters).
// Whenever this creature attacks, you may pay {E}{E}. If you do, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THRIVING_RHINO, "Thriving Rhino", "{2}{G}", &["Rhino"], 2, 3)
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
                .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                // Rules 107.14 / 118.12: paid at most once.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy {
                        amount: Amount::Fixed(2),
                    },
                    then: Some(Box::new(plus_one_counter(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature attacks, you may pay {E}{E}. If you do, put a +1/+1 counter on it."),
        )
}
