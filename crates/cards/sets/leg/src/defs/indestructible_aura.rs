use crate::ids::INDESTRUCTIBLE_AURA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::TargetSpec;

// Indestructible Aura: Prevent all damage that would be dealt to target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INDESTRUCTIBLE_AURA, "Indestructible Aura", "{W}").spell(
        vec![TargetSpec::creature()],
        DamageShield::to(DamageTo::Target(0)).effect(),
    )
}
