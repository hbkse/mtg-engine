use crate::helpers::*;
use crate::ids::WULFGAR_OF_ICEWIND_DALE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Wulfgar of Icewind Dale: Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
// If a creature you control attacking causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WULFGAR_OF_ICEWIND_DALE,
        "Wulfgar of Icewind Dale",
        "{3}{R}{G}",
        &["Human", "Barbarian"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::melee())
    // Rule 603.2d.
    .with_ability(Ability::Static(
        StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            EventFilter::new(EventKind::Attacked).object(creatures_you_control()),
        ),
    ))
}
