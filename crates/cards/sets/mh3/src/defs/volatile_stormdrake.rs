use crate::ids::VOLATILE_STORMDRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Volatile Stormdrake: Flying, hexproof from activated and triggered abilities
// When this creature enters, exchange control of this creature and target creature an opponent controls. If you do, you get {E}{E}{E}{E}, then sacrifice that creature unless you pay an amount of {E} equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLATILE_STORMDRAKE,
        "Volatile Stormdrake",
        "{1}{U}",
        &["Drake"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::HexproofFromAbilities)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::ExchangeControl {
                    a: Objects::This,
                    b: Objects::Target(0),
                }
                .named("exchanged"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exchanged"),
                        n: 1,
                    },
                    Effect::seq(vec![
                        Effect::energy(PlayerRef::Controller, 4),
                        Effect::PayOrElse {
                            payer: PlayerRef::Controller,
                            cost: ResolutionCost::Energy {
                                amount: Amount::Quantity {
                                    of: Objects::Target(0),
                                    what: Quantity::ManaValue,
                                },
                            },
                            then: None,
                            otherwise: Some(Box::new(Effect::sacrifice(Objects::Target(0)))),
                        },
                    ]),
                ),
            ]),
        )
        .with_text("When this creature enters, exchange control of this creature and target creature an opponent controls. If you do, you get {E}{E}{E}{E}, then sacrifice that creature unless you pay an amount of {E} equal to its mana value."),
    )
}
