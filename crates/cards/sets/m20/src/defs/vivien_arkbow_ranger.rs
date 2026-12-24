use crate::helpers::*;
use crate::ids::VIVIEN_ARKBOW_RANGER;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Vivien, Arkbow Ranger: +1: Distribute two +1/+1 counters among up to two target creatures. They gain trample until end of turn.
// −3: Target creature you control deals damage equal to its power to target creature or planeswalker.
// −5: You may reveal a creature card you own from outside the game and put it into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        VIVIEN_ARKBOW_RANGER,
        "Vivien, Arkbow Ranger",
        "{1}{G}{G}{G}",
        "Vivien",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            // Rules 115.6 / 601.2d: none, or each target gets at least one.
            vec![TargetSpec::creature().divided_among_up_to(2, 2)],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                },
                Effect::gain_keyword(Objects::EachTarget, Trample),
            ]),
        )
        .with_text("+1: Distribute two +1/+1 counters among up to two target creatures. They gain trample until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::creature_or_planeswalker().separate_word(),
            ],
            deals_its(0, 1, Quantity::Power),
        )
        .with_text("−3: Target creature you control deals damage equal to its power to target creature or planeswalker."),
    )
    .with_ability(
        Ability::loyalty(
            -5,
            vec![],
            Effect::from_outside_game_to_hand(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature)),
        )
        .with_text("−5: You may reveal a creature card you own from outside the game and put it into your hand."),
    )
}
