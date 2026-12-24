use crate::helpers::*;
use crate::ids::ADAPTIVE_GEMGUARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;

// Adaptive Gemguard: Tap two untapped artifacts and/or creatures you control: Put a +1/+1 counter on this creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADAPTIVE_GEMGUARD,
        "Adaptive Gemguard",
        "{3}{W}",
        &["Gnome"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::tap_matching(artifact_or_creature().you_control().tapped(false), 2)],
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Tap two untapped artifacts and/or creatures you control: Put a +1/+1 counter on this creature. Activate only as a sorcery."),
    )
}
