use crate::helpers::*;
use crate::ids::KOLODIN_TRIUMPH_CASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kolodin, Triumph Caster: Mounts and Vehicles you control have haste.
// Whenever a Mount you control enters, it becomes saddled until end of turn.
// Whenever a Vehicle you control enters, it becomes an artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOLODIN_TRIUMPH_CASTER,
        "Kolodin, Triumph Caster",
        "{R}{W}",
        &["Human", "Pilot"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::grant(
        mount_or_vehicle().you_control(),
        Keyword::Haste,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Mount").you_control()),
            vec![],
            Effect::BecomeSaddled(Objects::Triggering),
        )
        .with_text("Whenever a Mount you control enters, it becomes saddled until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Vehicle").you_control()),
            vec![],
            becomes_artifact_creature(Objects::Triggering, true),
        )
        .with_text(
            "Whenever a Vehicle you control enters, it becomes an artifact creature until end of turn.",
        ),
    )
}
