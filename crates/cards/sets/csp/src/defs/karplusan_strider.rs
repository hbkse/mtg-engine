use crate::ids::KARPLUSAN_STRIDER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color::{Black, Blue};
use mtg_engine_core::target::ObjectFilter;

// Karplusan Strider: This creature can't be the target of blue or black spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARPLUSAN_STRIDER,
        "Karplusan Strider",
        "{3}{G}",
        &["Yeti"],
        3,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached_self(),
        spells: Some(ObjectFilter::spell().color(Blue).color(Black)),
        abilities: None,
    }))
}
