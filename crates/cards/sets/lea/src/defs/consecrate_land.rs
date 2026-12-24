use crate::ids::CONSECRATE_LAND;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Consecrate Land: Enchant land
// Enchanted land has indestructible and can't be enchanted by other Auras.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CONSECRATE_LAND,
        "Consecrate Land",
        "{W}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
    }))
    .with_ability(Ability::Static(StaticAbility::CantBeEnchanted {
        filter: ObjectFilter::attached(),
        by: ObjectFilter::in_zone(FilterZone::Any)
            .subtype("Aura")
            .other(),
        keeps_attached: false,
    }))
}
