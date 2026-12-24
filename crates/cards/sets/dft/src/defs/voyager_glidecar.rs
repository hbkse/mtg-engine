use crate::helpers::*;
use crate::ids::VOYAGER_GLIDECAR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Voyager Glidecar: When this Vehicle enters, scry 1.
// Tap three other untapped creatures you control: Until end of turn, this Vehicle becomes an artifact creature and gains flying. Put a +1/+1 counter on it.
// Crew 1
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VOYAGER_GLIDECAR, "Voyager Glidecar", "{W}")
        .with_subtypes(&["Vehicle"])
        .with_pt(2, 3)
        .with_ability(
            Ability::when_enters(Effect::scry(1)).with_text("When this Vehicle enters, scry 1."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(ObjectFilter::creature().you_control().other(), 3)],
                vec![],
                Effect::seq(vec![
                    becomes_artifact_creature(Objects::This, true),
                    Effect::gain_keyword(Objects::This, Keyword::Flying),
                    plus_one_counter(Objects::This),
                ]),
            )
            .with_text("Tap three other untapped creatures you control: Until end of turn, this Vehicle becomes an artifact creature and gains flying. Put a +1/+1 counter on it."),
        )
        .with_ability(Ability::crew(1))
}
