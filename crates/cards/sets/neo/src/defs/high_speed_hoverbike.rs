use crate::ids::HIGH_SPEED_HOVERBIKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// High-Speed Hoverbike: Flash
// Flying
// When this Vehicle enters, tap up to one target creature.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HIGH_SPEED_HOVERBIKE, "High-Speed Hoverbike", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(2, 2)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::creature().optional()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("When this Vehicle enters, tap up to one target creature."),
        )
        .with_ability(Ability::crew(1))
}
