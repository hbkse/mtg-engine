use crate::helpers::*;
use crate::ids::THE_SPACE_FAMILY_GOBLINSON;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// The Space Family Goblinson: The Space Family Goblinson has trample as long as you've rolled three or more dice this turn.
// Whenever you roll a die, put a +1/+1 counter on The Space Family Goblinson.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_SPACE_FAMILY_GOBLINSON,
        "The Space Family Goblinson",
        "{2}{R}{G}",
        &["Goblin", "Guest"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::CountEvents {
                event: EventFilter::rolled_dice(Who::You),
                window: Window::ThisTurn,
            },
            n: 3,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::rolls_a_die(Who::You, vec![]),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever you roll a die, put a +1/+1 counter on The Space Family Goblinson."),
    )
}
