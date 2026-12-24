use crate::helpers::*;
use crate::ids::SYR_GINGER_THE_MEAL_ENDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Syr Ginger, the Meal Ender: Syr Ginger has trample, hexproof, and haste as long as an opponent controls a planeswalker.
// Whenever another artifact you control is put into a graveyard from the battlefield, put a +1/+1 counter on Syr Ginger and scry 1.
// {2}, {T}, Sacrifice Syr Ginger: You gain life equal to its power.
pub fn card() -> CardDefinition {
    let mut card = CardDefinition::creature(
        SYR_GINGER_THE_MEAL_ENDER,
        "Syr Ginger, the Meal Ender",
        "{2}",
        &["Food", "Knight"],
        3,
        1,
    )
    .legendary()
    .also_type(Artifact);
    for keyword in [Trample, Hexproof, Haste] {
        card = card.with_ability(while_opponent_has_planeswalker(keyword));
    }
    card.with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().with_type(Artifact).you_control().other()),
            vec![],
            Effect::seq(vec![Effect::plus_one_counters_on_self(1), Effect::scry(1)]),
        )
        .with_text("Whenever another artifact you control is put into a graveyard from the battlefield, put a +1/+1 counter on Syr Ginger and scry 1."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("{2}, {T}, Sacrifice Syr Ginger: You gain life equal to its power."),
    )
}

/// "Syr Ginger has [keyword] as long as an opponent controls a planeswalker."
fn while_opponent_has_planeswalker(keyword: Keyword) -> Ability {
    Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: count(
                ObjectFilter::permanent()
                    .with_type(Planeswalker)
                    .opponent_controls(),
            ),
            n: 1,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(keyword)),
        },
    )
}
