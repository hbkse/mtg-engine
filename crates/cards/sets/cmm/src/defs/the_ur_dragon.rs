use crate::helpers::*;
use crate::ids::THE_UR_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Ur-Dragon: Eminence — As long as The Ur-Dragon is in the command zone or on the battlefield, other Dragon spells you cast cost {1} less to cast.
// Flying
// Whenever one or more Dragons you control attack, draw that many cards, then you may put a permanent card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_UR_DRAGON,
        "The Ur-Dragon",
        "{4}{W}{U}{B}{R}{G}",
        &["Dragon", "Avatar"],
        10,
        10,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::this_in_command_zone_or_on_battlefield(),
        StaticAbility::CostReduction {
            spells: ObjectFilter::spell().subtype("Dragon").other(),
            amount: 1,
            per: None,
        },
    ))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once however many Dragons attack.
            Trigger::OneOrMore(
                EventFilter::attacked(Who::You).object(of_type("Dragon").you_control()),
            ),
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::EventAmount,
                },
                may_put_from_hand(permanent_card(FilterZone::Hand).you_own()),
            ]),
        )
        .with_text("Whenever one or more Dragons you control attack, draw that many cards, then you may put a permanent card from your hand onto the battlefield."),
    )
}
