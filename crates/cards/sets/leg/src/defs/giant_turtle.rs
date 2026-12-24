use crate::ids::GIANT_TURTLE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Giant Turtle: This creature can't attack if it attacked during your last turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIANT_TURTLE, "Giant Turtle", "{1}{G}{G}", &["Turtle"], 2, 4)
        .with_ability(Ability::as_long_as(
            Condition::Happened {
                event: EventFilter::new(EventKind::Attacked).object(ObjectFilter::attached_self()),
                window: Window::YourLastTurn,
            },
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantAttack,
            },
        ))
}
