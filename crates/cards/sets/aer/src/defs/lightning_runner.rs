use crate::helpers::*;
use crate::ids::LIGHTNING_RUNNER;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{DoubleStrike, Haste},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};

// Lightning Runner: Double strike, haste
// Whenever this creature attacks, you get {E}{E} (two energy counters), then you may pay eight {E}. If you pay, untap all creatures you control, and after this phase, there is an additional combat phase.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTNING_RUNNER,
        "Lightning Runner",
        "{3}{R}{R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[DoubleStrike, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::energy(PlayerRef::Controller, 2),
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy {
                        amount: Amount::Fixed(8),
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::Untap(Objects::Matching(creatures_you_control())),
                        Effect::additional_combat_phase(),
                    ]))),
                    otherwise: None,
                },
            ]),
        )
        .with_text("Whenever this creature attacks, you get {E}{E} (two energy counters), then you may pay eight {E}. If you pay, untap all creatures you control, and after this phase, there is an additional combat phase."),
    )
}
