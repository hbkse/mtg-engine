use crate::helpers::*;
use crate::ids::GOLDFURY_STRIDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Goldfury Strider: Trample
// Tap two untapped artifacts and/or creatures you control: Target creature gets +2/+0 until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLDFURY_STRIDER,
        "Goldfury Strider",
        "{4}{R}",
        &["Golem"],
        3,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::tap_matching(artifact_or_creature().you_control().tapped(false), 2)],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 0),
        )
        .with_text("Tap two untapped artifacts and/or creatures you control: Target creature gets +2/+0 until end of turn. Activate only as a sorcery."),
    )
}
