use crate::ids::CURSED_TOTEM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cursed Totem: Activated abilities of creatures can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CURSED_TOTEM, "Cursed Totem", "{2}").with_ability(Ability::Static(
        StaticAbility::cant_be_activated(ObjectFilter::creature()),
    ))
}
