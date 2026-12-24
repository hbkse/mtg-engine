use crate::ids::ISSHIN_TWO_HEAVENS_AS_ONE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Isshin, Two Heavens as One: If a creature attacking causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ISSHIN_TWO_HEAVENS_AS_ONE,
        "Isshin, Two Heavens as One",
        "{R}{W}{B}",
        &["Human", "Samurai"],
        3,
        4,
    )
    .legendary()
    // Rule 603.2d.
    .with_ability(Ability::Static(
        StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            EventFilter::new(EventKind::Attacked),
        ),
    ))
}
