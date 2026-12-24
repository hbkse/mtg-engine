use crate::ids::GEARSHIFT_ACE;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, TapCost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Gearshift Ace: First strike
// Whenever this creature crews a Vehicle, that Vehicle gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GEARSHIFT_ACE, "Gearshift Ace", "{1}{W}", &["Dwarf", "Pilot"], 2, 1)
        .with_keywords(&[FirstStrike])
        .with_ability(
            // Rule 702.122.
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Tapped)
                        .object(ObjectFilter::attached_self())
                        .with(EventPredicate::TappedToPay(vec![TapCost::Crew])),
                ),
                vec![],
                Effect::gain_keyword(Objects::TriggeringOther, FirstStrike),
            )
            .with_text("Whenever this creature crews a Vehicle, that Vehicle gains first strike until end of turn."),
        )
}
