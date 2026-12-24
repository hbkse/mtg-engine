use crate::helpers::*;
use crate::ids::HEAVY_FOG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Heavy Fog: Cast this spell only during the declare attackers step and only if you've been attacked this step.
// Prevent all damage that would be dealt to you this turn by attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEAVY_FOG, "Heavy Fog", "{1}{G}")
        .with_ability(cast_only_if_attacked_this_step())
        .spell(
            vec![],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .from_sources(ObjectFilter::creature().attacking())
                .effect(),
        )
}
