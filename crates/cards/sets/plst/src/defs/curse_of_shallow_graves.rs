use crate::helpers::*;
use crate::ids::CURSE_OF_SHALLOW_GRAVES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ControllerFilter;

// Curse of Shallow Graves: Enchant player
// Whenever a player attacks enchanted player with one or more creatures, that attacking player may create a tapped 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(CURSE_OF_SHALLOW_GRAVES, "Curse of Shallow Graves", "{2}{B}", ControllerFilter::Any)
        .with_subtypes(&["Aura", "Curse"])
        .with_ability(
            Ability::triggered(
            // Rule 508.3e. The attacking player is the active player.
            Trigger::AttacksPlayer { attacker: Who::Any, defender: Who::EnchantedPlayer }, vec![], Effect::ForEachPlayer {
                players: PlayerRef::ActivePlayer,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(
                        Effect::create_tokens_for(
                            PlayerRef::ThatPlayer,
                            token("m10", token_ids::ZOMBIE_2_2_BLACK),
                            Amount::Fixed(1),
                        )
                        .tokens_tapped(),
                    ),
                }),
            })
            .with_text("Whenever a player attacks enchanted player with one or more creatures, that attacking player may create a tapped 2/2 black Zombie creature token."),
        )
}
