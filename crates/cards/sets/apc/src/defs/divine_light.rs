use crate::helpers::*;
use crate::ids::DIVINE_LIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};

// Divine Light: Prevent all damage that would be dealt this turn to creatures you control.
pub fn card() -> CardDefinition {
    // Rule 615: creatures that arrive later are protected too.
    CardDefinition::sorcery(DIVINE_LIGHT, "Divine Light", "{W}").spell(
        vec![],
        DamageShield::to(DamageTo::Each(creatures_you_control())).effect(),
    )
}
