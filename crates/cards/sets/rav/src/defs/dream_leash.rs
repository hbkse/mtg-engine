use crate::ids::DREAM_LEASH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dream Leash: Enchant permanent
// You can't choose an untapped permanent as this spell's target as you cast it.
// You control enchanted permanent.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DREAM_LEASH,
        "Dream Leash",
        "{3}{U}{U}",
        ObjectFilter::permanent(),
    )
    .with_ability(Ability::Static(StaticAbility::CastTargetRestriction {
        allowed: ObjectFilter::permanent().tapped(true),
    }))
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
