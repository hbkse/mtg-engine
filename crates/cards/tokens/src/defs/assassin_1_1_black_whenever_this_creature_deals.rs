use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::Color;

/// A 1/1 black Assassin creature token with "Whenever this creature deals
/// combat damage to a player, that player loses the game."
pub fn token() -> CardDefinition {
    creature("Assassin", &[Color::Black], &["Assassin"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::LoseGame {
                player: PlayerRef::Triggering,
            },
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, that player loses the game.",
        ),
    )
}
