use crate::helpers::*;
use crate::ids::CAMERA_LAUNCHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects};

// Camera Launcher: Exhaust — {3}: Put a +1/+1 counter on this creature. Create a 1/1 colorless Thopter artifact creature token with flying. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAMERA_LAUNCHER,
        "Camera Launcher",
        "{3}",
        &["Construct"],
        2,
        2,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{3}"))],
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::This),
                Effect::create_tokens(token("dft", token_ids::THOPTER_1_1_COLORLESS), 1),
            ]),
            false,
        )
        .with_text("Exhaust — {3}: Put a +1/+1 counter on this creature. Create a 1/1 colorless Thopter artifact creature token with flying."),
    )
}
