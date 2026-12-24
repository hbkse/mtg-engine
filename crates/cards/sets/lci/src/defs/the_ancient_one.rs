use crate::helpers::*;
use crate::ids::THE_ANCIENT_ONE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// The Ancient One: Descend 8 — The Ancient One can't attack or block unless there are eight or more permanent cards in your graveyard.
// {2}{U}{B}: Draw a card, then discard a card. When you discard a card this way, target player mills cards equal to its mana value.
pub fn card() -> CardDefinition {
    let not_descended = || {
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: count(permanent_card(FilterZone::Graveyard).you_control()),
            n: 8,
        }))
    };
    CardDefinition::creature(
        THE_ANCIENT_ONE,
        "The Ancient One",
        "{U}{B}",
        &["Spirit", "God"],
        8,
        8,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        not_descended(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
    .with_ability(Ability::as_long_as(
        not_descended(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{B}")],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                discard(1).named("discarded"),
                // Rule 603.12: the reflexive trigger, only if a card was
                // discarded; the discarded card is the one it names.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::named("discarded"),
                            what: Aggregate::Count,
                        },
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::player()],
                        effect: Box::new(Effect::Mill {
                            player: PlayerRef::Target(0),
                            count: Amount::Quantity {
                                of: Objects::named("discarded"),
                                what: Quantity::ManaValue,
                            },
                        }),
                    },
                ),
            ]),
        )
        .with_text("{2}{U}{B}: Draw a card, then discard a card. When you discard a card this way, target player mills cards equal to its mana value."),
    )
}
