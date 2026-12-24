use crate::helpers::*;
use crate::ids::TREASURE_TROVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Treasure Trove: {2}{U}{U}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TREASURE_TROVE, "Treasure Trove", "{2}{U}{U}").with_ability(
        Ability::activated(vec![mana("{2}{U}{U}")], vec![], Effect::draw(1))
            .with_text("{2}{U}{U}: Draw a card."),
    )
}
