use crate::helpers::*;
use crate::ids::CUTTHROAT_CENTURION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Cutthroat Centurion: Sacrifice another artifact or creature: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CUTTHROAT_CENTURION,
        "Cutthroat Centurion",
        "{2}{B}",
        &["Phyrexian", "Warrior"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated_once_per_turn(
            vec![Cost::SacrificeMatching(artifact_or_creature().other())],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Sacrifice another artifact or creature: This creature gets +2/+2 until end of turn. Activate only once each turn."),
    )
}
