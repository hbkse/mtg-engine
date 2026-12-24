use crate::helpers::*;
use crate::ids::LO_AND_LI_ROYAL_ADVISORS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Lo and Li, Royal Advisors: Whenever an opponent discards a card or mills one or more cards, put a +1/+1 counter on each Advisor you control.
// {2}{U/B}: Target player mills four cards. (They put the top four cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LO_AND_LI_ROYAL_ADVISORS,
        "Lo and Li, Royal Advisors",
        "{2}{B}{B}",
        &["Human", "Advisor"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::discards(Who::Opponent),
                Trigger::OneOrMore(EventFilter::milled(
                    Who::Opponent,
                    ObjectFilter::in_zone(FilterZone::Any),
                )),
            ]),
            vec![],
            plus_one_counter_on(Objects::Matching(
                ObjectFilter::permanent().subtype("Advisor").you_control(),
            )),
        )
        .with_text("Whenever an opponent discards a card or mills one or more cards, put a +1/+1 counter on each Advisor you control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U/B}")],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(4),
            },
        )
        .with_text("{2}{U/B}: Target player mills four cards."),
    )
}
