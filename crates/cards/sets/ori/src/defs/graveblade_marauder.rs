use crate::helpers::*;
use crate::ids::GRAVEBLADE_MARAUDER;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Graveblade Marauder: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// Whenever this creature deals combat damage to a player, that player loses life equal to the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVEBLADE_MARAUDER,
        "Graveblade Marauder",
        "{2}{B}",
        &["Human", "Warrior"],
        1,
        4,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Triggering,
                amount: count(creature_card_in_your_graveyard()),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, that player loses life equal to the number of creature cards in your graveyard."),
    )
}
