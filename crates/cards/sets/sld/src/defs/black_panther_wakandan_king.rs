use crate::helpers::*;
use crate::ids::BLACK_PANTHER_WAKANDAN_KING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Black Panther, Wakandan King: First strike
// Survey the Realm — Whenever Black Panther or another creature you control enters, put a +1/+1 counter on target land you control.
// Mine Vibranium — {3}: Move all +1/+1 counters from target land you control onto target creature. If one or more +1/+1 counters are moved this way, you gain that much life and draw a card.
pub fn card() -> CardDefinition {
    let on_the_land = || Amount::Quantity {
        of: Objects::Target(0),
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    // Rule 122.5: they all move or none does (the creature is the land, or
    // can't have counters put on it), so what moved is what left the land.
    let moved = || Amount::Minus(Box::new(Amount::named("before")), Box::new(on_the_land()));
    CardDefinition::creature(BLACK_PANTHER_WAKANDAN_KING, "Black Panther, Wakandan King", "{G}{W}", &["Human", "Noble", "Hero"], 2, 2)
        .legendary()
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::enters(creatures_you_control().other()),
                ]),
                vec![land_you_control()],
                plus_counter(Objects::Target(0)),
            )
            .with_text("Survey the Realm — Whenever Black Panther or another creature you control enters, put a +1/+1 counter on target land you control."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![land_you_control(), TargetSpec::creature().separate_word()],
                Effect::seq(vec![
                    Effect::call_amount("before", on_the_land()),
                    Effect::MoveCounters {
                        from: Objects::Target(0),
                        to: Objects::Target(1),
                        counter: Some(CounterKind::PlusOnePlusOne),
                        count: None,
                    },
                    Effect::when(
                        Condition::AmountAtLeast { amount: moved(), n: 1 },
                        Effect::seq(vec![
                            Effect::GainLife {
                                player: PlayerRef::Controller,
                                amount: moved(),
                            },
                            Effect::draw(1),
                        ]),
                    ),
                ]),
            )
            .with_text("Mine Vibranium — {3}: Move all +1/+1 counters from target land you control onto target creature. If one or more +1/+1 counters are moved this way, you gain that much life and draw a card."),
        )
}
