use crate::helpers::ice_age::set_snow;
use crate::ids::MELTING;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Melting: All lands are no longer snow.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MELTING, "Melting", "{3}{R}").with_ability(Ability::Static(
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            changes: set_snow(false),
        },
    ))
}
