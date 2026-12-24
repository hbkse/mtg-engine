use crate::ids::IMPERIAL_MASK;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Imperial Mask: When this enchantment enters, if it's not a token, each of your teammates creates a token that's a copy of this enchantment.
// You have hexproof. (You can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    // The teammate trigger does nothing in a two-player game (no teams).
    CardDefinition::enchantment(IMPERIAL_MASK, "Imperial Mask", "{4}{W}").with_ability(
        Ability::Static(StaticAbility::you_have(Ability::Keyword(Keyword::Hexproof))),
    )
}
