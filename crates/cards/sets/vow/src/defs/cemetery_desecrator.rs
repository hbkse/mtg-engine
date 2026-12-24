use crate::ids::CEMETERY_DESECRATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cemetery Desecrator: Menace
// When this creature enters or dies, exile another card from a graveyard. When you do, choose one —
// • Remove X counters from target permanent, where X is the mana value of the exiled card.
// • Target creature an opponent controls gets -X/-X until end of turn, where X is the mana value of the exiled card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEMETERY_DESECRATOR,
        "Cemetery Desecrator",
        "{4}{B}{B}",
        &["Zombie"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_graveyard().other(),
                    1,
                ).named("chosen"),
                Effect::exile(Objects::named("chosen")).named("exiled"),
                // Rule 603.12: "When you do", only if a card was exiled.
                Effect::SetX(Amount::Aggregate {
                    over: Objects::named("exiled"),
                    what: Aggregate::TotalManaValue,
                }),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::named("exiled"),
                            what: Aggregate::Count,
                        },
                        n: 1,
                    },
                    Effect::reflexive_modal(
                        vec![
                            (
                                vec![TargetSpec::object(ObjectFilter::permanent())],
                                Effect::RemoveCountersOfAnyKind {
                                    from: Objects::Target(0),
                                    count: Amount::X,
                                },
                            ),
                            (
                                vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
                                Effect::Pump {
                                    what: Objects::Target(0),
                                    power: Amount::Scaled(Box::new(Amount::X), -1),
                                    toughness: Amount::Scaled(Box::new(Amount::X), -1),
                                },
                            ),
                        ],
                        Amount::Fixed(1),
                        false,
                    ),
                ),
            ]),
        )
        .with_text("When this creature enters or dies, exile another card from a graveyard. When you do, choose one —\n• Remove X counters from target permanent, where X is the mana value of the exiled card.\n• Target creature an opponent controls gets -X/-X until end of turn, where X is the mana value of the exiled card."),
    )
}
