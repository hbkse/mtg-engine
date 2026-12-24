use crate::ids::GOBLIN_ROCK_SLED;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Goblin Rock Sled: Trample
// This creature doesn't untap during your untap step if it attacked during your last turn.
// This creature can't attack unless defending player controls a Mountain.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_ROCK_SLED,
        "Goblin Rock Sled",
        "{1}{R}",
        &["Goblin"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    // Rule 500.1: "your last turn" is its controller's most recent turn.
    .with_ability(Ability::as_long_as(
        Condition::Happened {
            event: EventFilter::new(EventKind::Attacked).object(ObjectFilter::attached_self()),
            window: Window::YourLastTurn,
        },
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        },
    ))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::permanent().subtype("Mountain"),
        ),
    }))
}
