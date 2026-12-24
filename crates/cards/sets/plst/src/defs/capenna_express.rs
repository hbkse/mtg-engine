use crate::helpers::*;
use crate::ids::CAPENNA_EXPRESS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Capenna Express: Sacrifice a Treasure: This Vehicle becomes an artifact creature until end of turn.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CAPENNA_EXPRESS, "Capenna Express", "{3}{G}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().subtype("Treasure").you_control(),
                )],
                vec![],
                becomes_artifact_creature(Objects::This, true),
            )
            .with_text("Sacrifice a Treasure: This Vehicle becomes an artifact creature until end of turn."),
        )
        .with_ability(Ability::crew(3))
}
