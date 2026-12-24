use crate::ids::AZORIUS_FIRST_WING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Azorius First-Wing: Flying, protection from enchantments
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZORIUS_FIRST_WING,
        "Azorius First-Wing",
        "{W}{U}",
        &["Griffin"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Enchantment),
    ))
}
