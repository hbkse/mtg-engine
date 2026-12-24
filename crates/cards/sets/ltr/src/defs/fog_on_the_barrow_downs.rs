use crate::helpers::*;
use crate::ids::FOG_ON_THE_BARROW_DOWNS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fog on the Barrow-Downs: Enchant creature
// Enchanted creature is a Spirit and can't attack or block. (It loses all other creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FOG_ON_THE_BARROW_DOWNS,
        "Fog on the Barrow-Downs",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    // Rule 205.1a: it loses its other creature types.
    .with_ability(becomes(CharacteristicChanges {
        set_subtypes: Some(strings(&["Spirit"])),
        ..Default::default()
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
}
