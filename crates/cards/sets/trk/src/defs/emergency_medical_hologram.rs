use crate::helpers::*;
use crate::ids::EMERGENCY_MEDICAL_HOLOGRAM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Emergency Medical Hologram: When this creature enters, put a +1/+1 counter on target creature. You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMERGENCY_MEDICAL_HOLOGRAM,
        "Emergency Medical Hologram",
        "{W}",
        &["Illusion", "Doctor"],
        0,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![plus_counter(0), Effect::gain_life(1)]),
        )
        .with_text(
            "When this creature enters, put a +1/+1 counter on target creature. You gain 1 life.",
        ),
    )
}
