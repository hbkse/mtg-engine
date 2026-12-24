use crate::helpers::*;
use crate::ids::STONEBINDERS_FAMILIAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Stonebinder's Familiar: Whenever one or more cards are put into exile during your turn, put a +1/+1 counter on this creature. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEBINDERS_FAMILIAR,
        "Stonebinder's Familiar",
        "{W}",
        &["Spirit", "Dog"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::While {
                trigger: Box::new(Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Exile)
                        .object(ObjectFilter::in_zone(FilterZone::Any).token(false)),
                )),
                condition: Condition::YourTurn,
            },
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever one or more cards are put into exile during your turn, put a +1/+1 counter on this creature. This ability triggers only once each turn."),
    )
}
