use crate::ids::ENTHRALLING_HOLD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Enthralling Hold: Enchant creature
// You can't choose an untapped creature as this spell's target as you cast it.
// You control enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ENTHRALLING_HOLD,
        "Enthralling Hold",
        "{3}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::CastTargetRestriction {
        allowed: ObjectFilter::permanent().tapped(true),
    }))
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
