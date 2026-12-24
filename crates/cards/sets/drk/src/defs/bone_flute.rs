use crate::helpers::*;
use crate::ids::BONE_FLUTE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bone Flute: {2}, {T}: All creatures get -1/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BONE_FLUTE, "Bone Flute", "{3}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::pump(Objects::Matching(ObjectFilter::creature()), -1, 0),
        )
        .with_text("{2}, {T}: All creatures get -1/-0 until end of turn."),
    )
}
