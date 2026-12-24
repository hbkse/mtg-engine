use crate::helpers::*;
use crate::ids::TOMEBOUND_LICH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;

// Tomebound Lich: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// Whenever this creature enters or deals combat damage to a player, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOMEBOUND_LICH,
        "Tomebound Lich",
        "{1}{U}{B}",
        &["Zombie", "Wizard"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::this_deals_combat_damage_to_player(),
            ]),
            vec![],
            loot(),
        )
        .with_text("Whenever this creature enters or deals combat damage to a player, draw a card, then discard a card."),
    )
}
