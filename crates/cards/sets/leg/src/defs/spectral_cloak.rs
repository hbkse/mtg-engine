use crate::ids::SPECTRAL_CLOAK;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Spectral Cloak: Enchant creature
// Enchanted creature has shroud as long as it's untapped.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPECTRAL_CLOAK,
        "Spectral Cloak",
        "{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::Attached,
            filter: ObjectFilter::permanent().tapped(false),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Shroud)),
        },
    ))
}
