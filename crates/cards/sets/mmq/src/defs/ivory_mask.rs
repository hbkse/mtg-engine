use crate::ids::IVORY_MASK;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Ivory Mask: You have shroud. (You can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(IVORY_MASK, "Ivory Mask", "{2}{W}{W}").with_ability(
        Ability::Static(StaticAbility::you_have(Ability::Keyword(Keyword::Shroud))),
    )
}
