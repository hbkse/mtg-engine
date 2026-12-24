use crate::ids::UMBRA_MYSTIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Umbra Mystic: Auras attached to permanents you control have umbra armor. (If an enchanted permanent you control would be destroyed, instead remove all damage from it and destroy an Aura attached to it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UMBRA_MYSTIC,
        "Umbra Mystic",
        "{2}{W}",
        &["Human", "Wizard"],
        2,
        2,
    )
    // Rules 702.89a / 613.1f.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .subtype("Aura")
            .attached_to(ObjectFilter::permanent().you_control()),
        ability: Box::new(Ability::umbra_armor()),
    }))
}
