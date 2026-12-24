use crate::ids::VETERAN_MOTORIST;
use mtg_engine_core::ability::{Ability, TapCost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Veteran Motorist: When this creature enters, scry 2.
// Whenever this creature crews a Vehicle, that Vehicle gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_MOTORIST,
        "Veteran Motorist",
        "{R}{W}",
        &["Dwarf", "Pilot"],
        3,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::scry(2)).with_text("When this creature enters, scry 2."),
    )
    .with_ability(
        // Rule 702.122.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Tapped)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::TappedToPay(vec![TapCost::Crew])),
            ),
            vec![],
            Effect::pump(Objects::TriggeringOther, 1, 1),
        )
        .with_text(
            "Whenever this creature crews a Vehicle, that Vehicle gets +1/+1 until end of turn.",
        ),
    )
}
