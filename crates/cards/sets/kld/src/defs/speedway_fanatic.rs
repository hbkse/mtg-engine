use crate::ids::SPEEDWAY_FANATIC;
use mtg_engine_core::ability::{Ability, Keyword::Haste, TapCost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Speedway Fanatic: Haste
// Whenever this creature crews a Vehicle, that Vehicle gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPEEDWAY_FANATIC,
        "Speedway Fanatic",
        "{1}{R}",
        &["Human", "Pilot"],
        2,
        1,
    )
    .with_keywords(&[Haste])
    .with_ability(
        // Rule 702.122.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Tapped)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::TappedToPay(vec![TapCost::Crew])),
            ),
            vec![],
            Effect::gain_keyword(Objects::TriggeringOther, Haste),
        )
        .with_text(
            "Whenever this creature crews a Vehicle, that Vehicle gains haste until end of turn.",
        ),
    )
}
