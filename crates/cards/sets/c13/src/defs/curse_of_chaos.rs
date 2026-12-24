use crate::ids::CURSE_OF_CHAOS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ControllerFilter;

// Curse of Chaos: Enchant player
// Whenever a player attacks enchanted player with one or more creatures, that attacking player may discard a card. If the player does, they draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(CURSE_OF_CHAOS, "Curse of Chaos", "{2}{R}", ControllerFilter::Any)
        .with_subtypes(&["Aura", "Curse"])
        .with_ability(
            Ability::triggered(
            // Rule 508.3e. The attacking player is the active player.
            Trigger::AttacksPlayer { attacker: Who::Any, defender: Who::EnchantedPlayer }, vec![], Effect::PayOrElse {
                payer: PlayerRef::ActivePlayer,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::DrawCards {
                    player: PlayerRef::ActivePlayer,
                    count: Amount::Fixed(1),
                })),
                otherwise: None,
            })
            .with_text("Whenever a player attacks enchanted player with one or more creatures, that attacking player may discard a card. If the player does, they draw a card."),
        )
}
