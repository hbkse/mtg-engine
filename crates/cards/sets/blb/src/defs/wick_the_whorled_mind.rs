use crate::helpers::*;
use crate::ids::WICK_THE_WHORLED_MIND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wick, the Whorled Mind: Whenever Wick or another Rat you control enters, create a 1/1 black Snail creature token if you don't control a Snail. Otherwise, put a +1/+1 counter on a Snail you control.
// {U}{B}{R}, Sacrifice a Snail: Wick deals damage equal to the sacrificed creature's power to each opponent. Then draw cards equal to the sacrificed creature's power.
pub fn card() -> CardDefinition {
    let snails = || ObjectFilter::permanent().subtype("Snail").you_control();
    // Rule 608.2h: its power as it last existed.
    let power = || Amount::Aggregate {
        over: Objects::PaidForCost,
        what: Aggregate::TotalPowerAsLastExisted,
    };
    CardDefinition::creature(
        WICK_THE_WHORLED_MIND,
        "Wick, the Whorled Mind",
        "{3}{B}",
        &["Rat", "Warlock"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // "Wick" triggers it whatever its creature types.
            Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Rat"),
            ])),
            vec![],
            Effect::if_else(
                you_control_one(snails()),
                Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, snails(), 1).named("chosen"),
                    plus_one_counter(Objects::named("chosen")),
                ]),
                Effect::create_tokens(token("blb", token_ids::SNAIL), 1),
            ),
        )
        .with_text("Whenever Wick or another Rat you control enters, create a 1/1 black Snail creature token if you don't control a Snail. Otherwise, put a +1/+1 counter on a Snail you control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}{B}{R}"), Cost::SacrificeMatching(snails())],
            vec![],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: power(),
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: power(),
                },
            ]),
        )
        .with_text("{U}{B}{R}, Sacrifice a Snail: Wick deals damage equal to the sacrificed creature's power to each opponent. Then draw cards equal to the sacrificed creature's power."),
    )
}
