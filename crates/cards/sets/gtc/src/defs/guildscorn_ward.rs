use crate::ids::GUILDSCORN_WARD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Guildscorn Ward: Enchant creature
// Enchanted creature has protection from multicolored.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GUILDSCORN_WARD,
        "Guildscorn Ward",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).multicolored(),
        )),
    }))
}
