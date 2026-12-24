use crate::ids::UPWELLING;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Upwelling: Players don't lose unspent mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UPWELLING, "Upwelling", "{3}{G}").with_ability(Ability::Static(
        // Rule 106.4.
        StaticAbility::KeepUnspentMana {
            mana: None,
            who: Who::Any,
        },
    ))
}
