use crate::helpers::*;
use crate::ids::ARGENTUM_MASTICORE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Argentum Masticore: First strike, protection from multicolored
// At the beginning of your upkeep, sacrifice this creature unless you discard a card. When you discard a card this way, destroy target nonland permanent an opponent controls with mana value less than or equal to the mana value of the discarded card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARGENTUM_MASTICORE,
        "Argentum Masticore",
        "{5}",
        &["Phyrexian", "Masticore"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).multicolored(),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                // Rule 603.12: "when you discard a card this way".
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        nonland_permanent().opponent_controls().max_mana_value_amount(
                            Amount::Aggregate {
                                over: Objects::named("paid"),
                                what: Aggregate::TotalManaValue,
                            },
                        ),
                    )],
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                })),
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice this creature unless you discard a card. When you discard a card this way, destroy target nonland permanent an opponent controls with mana value less than or equal to the mana value of the discarded card."),
    )
}
