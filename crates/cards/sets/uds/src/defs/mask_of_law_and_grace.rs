use crate::ids::MASK_OF_LAW_AND_GRACE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mask of Law and Grace: Enchant creature
// Enchanted creature has protection from black and from red.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MASK_OF_LAW_AND_GRACE,
        "Mask of Law and Grace",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
        )),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
        )),
    }))
}
