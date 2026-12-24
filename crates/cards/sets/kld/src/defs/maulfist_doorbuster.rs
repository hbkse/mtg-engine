use crate::ids::MAULFIST_DOORBUSTER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Maulfist Doorbuster: When this creature enters, you get {E}{E} (two energy counters).
// Whenever this creature attacks, you may pay {E}. If you do, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAULFIST_DOORBUSTER,
        "Maulfist Doorbuster",
        "{3}{R}",
        &["Human", "Warrior"],
        4,
        2,
    )
    .with_ability(Ability::when_enters(Effect::energy(PlayerRef::Controller, 2)).with_text("When this creature enters, you get {E}{E} (two energy counters)."))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy {
                    amount: Amount::Fixed(1),
                },
                then: Some(Box::new(Effect::restrict(
                    Objects::Target(0),
                    Restriction::CantBlock,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {E}. If you do, target creature can't block this turn."),
    )
}
