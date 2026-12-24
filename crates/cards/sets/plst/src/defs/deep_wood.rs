use crate::helpers::*;
use crate::ids::DEEP_WOOD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Deep Wood: Cast this spell only during the declare attackers step and only if you've been attacked this step.
// Prevent all damage that would be dealt to you this turn by attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEEP_WOOD, "Deep Wood", "{1}{G}")
        .with_ability(cast_only_if_attacked_this_step())
        .spell(
            vec![],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .from_sources(ObjectFilter::creature().attacking())
                .effect(),
        )
}
