use crate::ids::SHIELDED_PASSAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::TargetSpec;

// Shielded Passage: Prevent all damage that would be dealt to target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHIELDED_PASSAGE, "Shielded Passage", "{W}").spell(
        vec![TargetSpec::creature()],
        DamageShield::to(DamageTo::Target(0)).effect(),
    )
}
