use crate::ids::ANTI_MAGIC_AURA;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Anti-Magic Aura: Enchant creature
// Enchanted creature can't be the target of spells and can't be enchanted by other Auras.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ANTI_MAGIC_AURA,
        "Anti-Magic Aura",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached(),
        spells: Some(ObjectFilter::spell()),
        abilities: None,
    }))
    .with_ability(Ability::Static(StaticAbility::CantBeEnchanted {
        filter: ObjectFilter::attached(),
        by: ObjectFilter::in_zone(FilterZone::Any)
            .subtype("Aura")
            .other(),
        keeps_attached: false,
    }))
}
