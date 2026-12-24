use crate::helpers::*;
use crate::ids::LOCKE_COLE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;

// Locke Cole: Deathtouch, lifelink
// Whenever Locke Cole deals combat damage to a player, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOCKE_COLE, "Locke Cole", "{1}{U}{B}", &["Human", "Rogue"], 2, 3)
        .legendary()
        .with_keywords(&[Deathtouch, Lifelink])
        .with_ability(
            Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], loot())
                .with_text("Whenever Locke Cole deals combat damage to a player, draw a card, then discard a card."),
        )
}
