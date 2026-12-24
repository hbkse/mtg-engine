use crate::helpers::*;
use crate::ids::WICKS_PATROL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wick's Patrol: When this creature enters, mill three cards. When you do, target creature an opponent controls gets -X/-X until end of turn, where X is the greatest mana value among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WICKS_PATROL,
        "Wick's Patrol",
        "{4}{B}{B}",
        &["Rat", "Warlock"],
        5,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            }.named("milled"),
            // Rule 603.12: a reflexive trigger, only when three cards were
            // milled (a shorter library mills fewer and it doesn't
            // trigger); X is computed as it resolves (608.2h).
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("milled"),
                    n: 3,
                },
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(opponents_creature())],
                    effect: Box::new({
                        let x = Amount::Aggregate {
                            over: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                            what: Aggregate::GreatestManaValue,
                        };
                        Effect::Pump {
                            what: Objects::Target(0),
                            power: Amount::Scaled(Box::new(x.clone()), -1),
                            toughness: Amount::Scaled(Box::new(x), -1),
                        }
                    }),
                },
            ),
        ]))
        .with_text("When this creature enters, mill three cards. When you do, target creature an opponent controls gets -X/-X until end of turn, where X is the greatest mana value among cards in your graveyard."),
    )
}
