use crate::ids::ELECTROZOA;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::turn::Step;

// Electrozoa: Flash
// Flying
// When this creature enters, you get {E}{E} (two energy counters).
// At the beginning of your first main phase, tap this creature unless you pay {E}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELECTROZOA, "Electrozoa", "{2}{U}", &["Jellyfish"], 3, 1)
        .with_keywords(&[Flash, Flying])
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
                .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::triggered(
                // Rule 505.1a: the precombat main phase is the first.
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy {
                        amount: Amount::Fixed(1),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::Tap(Objects::This))),
                },
            )
            .with_text(
                "At the beginning of your first main phase, tap this creature unless you pay {E}.",
            ),
        )
}
