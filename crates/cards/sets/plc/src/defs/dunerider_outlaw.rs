use crate::helpers::*;
use crate::ids::DUNERIDER_OUTLAW;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Dunerider Outlaw: Protection from green
// At the beginning of each end step, if this creature dealt damage to an opponent this turn, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUNERIDER_OUTLAW,
        "Dunerider Outlaw",
        "{B}{B}",
        &["Human", "Rebel", "Rogue"],
        1,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Green),
    ))
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            // Rule 603.4: an intervening "if" clause.
            Condition::Happened {
                event: EventFilter::player_dealt_damage(Who::Opponent, None)
                    .source(ObjectFilter::in_zone(FilterZone::Any).this()),
                window: Window::ThisTurn,
            },
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("At the beginning of each end step, if this creature dealt damage to an opponent this turn, put a +1/+1 counter on it."),
    )
}
