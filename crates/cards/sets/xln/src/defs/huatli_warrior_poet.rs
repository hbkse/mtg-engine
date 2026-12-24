use crate::helpers::*;
use crate::ids::HUATLI_WARRIOR_POET;
use crate::token_ids;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Huatli, Warrior Poet: +2: You gain life equal to the greatest power among creatures you control.
// 0: Create a 3/3 green Dinosaur creature token with trample.
// −X: Huatli deals X damage divided as you choose among any number of target creatures. Creatures dealt damage this way can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        HUATLI_WARRIOR_POET,
        "Huatli, Warrior Poet",
        "{3}{R}{W}",
        "Huatli",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::GreatestPower,
                },
            },
        )
        .with_text("+2: You gain life equal to the greatest power among creatures you control."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::create_tokens(token("xln", token_ids::DINOSAUR_3_3_GREEN_TRAMPLE), 1),
        )
        .with_text("0: Create a 3/3 green Dinosaur creature token with trample."),
    )
    .with_ability(
        Ability::loyalty_minus_x(
            vec![TargetSpec::object(ObjectFilter::creature()).divided_x()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                }
                .named("damaged"),
                Effect::restrict(
                    Objects::Matching(ObjectFilter::creature().among(Objects::named("damaged"))),
                    Restriction::CantBlock,
                ),
            ]),
        )
        .with_text("−X: Huatli deals X damage divided as you choose among any number of target creatures. Creatures dealt damage this way can't block this turn."),
    )
}
