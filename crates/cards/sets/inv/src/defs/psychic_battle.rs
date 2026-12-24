use crate::ids::PSYCHIC_BATTLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::*;

// Psychic Battle: Whenever a player chooses one or more targets, each player reveals the top card of their library. The player who reveals the card with the greatest mana value may change the target or targets. If two or more cards are tied for greatest, the target or targets remain unchanged. Changing targets this way doesn't trigger abilities of permanents named Psychic Battle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PSYCHIC_BATTLE, "Psychic Battle", "{3}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::TargetsChosen).with(EventPredicate::Not(Box::new(
                    EventPredicate::TargetsChangedBy(
                        ObjectFilter::in_zone(FilterZone::Any).named("Psychic Battle"),
                    ),
                ))),
            ),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top_card(PlayerRef::EachPlayer)),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::when(
                        revealed_the_greatest(),
                        // Rule 115.7c: all, some or none of them (ruling).
                        Effect::ChosenBy {
                            chooser: PlayerRef::ThatPlayer,
                            effect: Box::new(Effect::ChangeAnyTargetsOfTarget { target: Objects::Triggering }),
                        },
                    )),
                },
            ]),
        )
        .with_text("Whenever a player chooses one or more targets, each player reveals the top card of their library. The player who reveals the card with the greatest mana value may change the target or targets. If two or more cards are tied for greatest, the target or targets remain unchanged. Changing targets this way doesn't trigger abilities of permanents named Psychic Battle."),
    )
}

fn top_card(of: PlayerRef) -> Objects {
    Objects::TopOfLibrary {
        of,
        count: Box::new(Amount::Fixed(1)),
    }
}

/// "That player" revealed a card, and no other player one with as great a
/// mana value (rule 202.3); a player with an empty library revealed none
/// (ruling).
fn revealed_the_greatest() -> Condition {
    let revealed_by = |who| Amount::Aggregate {
        over: top_card(who),
        what: Aggregate::Count,
    };
    let mana_value = |who| {
        Box::new(Amount::Quantity {
            of: top_card(who),
            what: Quantity::ManaValue,
        })
    };
    Condition::All(vec![
        Condition::AmountAtLeast {
            amount: revealed_by(PlayerRef::ThatPlayer),
            n: 1,
        },
        Condition::Any(vec![
            Condition::AmountEquals {
                amount: revealed_by(PlayerRef::EachOtherThanThatPlayer),
                n: 0,
            },
            Condition::AmountAtLeast {
                amount: Amount::Minus(
                    mana_value(PlayerRef::ThatPlayer),
                    mana_value(PlayerRef::EachOtherThanThatPlayer),
                ),
                n: 1,
            },
        ]),
    ])
}
