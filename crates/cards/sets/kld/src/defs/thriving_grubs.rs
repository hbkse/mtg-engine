use crate::helpers::*;
use crate::ids::THRIVING_GRUBS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};

// Thriving Grubs: When this creature enters, you get {E}{E} (two energy counters).
// Whenever this creature attacks, you may pay {E}{E}. If you do, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THRIVING_GRUBS, "Thriving Grubs", "{1}{R}", &["Gremlin"], 2, 1)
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
                    then: Some(Box::new(plus_one_counter(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature attacks, you may pay {E}{E}. If you do, put a +1/+1 counter on it."),
        )
}
