use crate::ids::CURSE_OF_INERTIA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Curse of Inertia: Enchant player
// Whenever a player attacks enchanted player with one or more creatures, that attacking player may tap or untap target permanent of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(CURSE_OF_INERTIA, "Curse of Inertia", "{2}{U}", ControllerFilter::Any)
        .with_subtypes(&["Aura", "Curse"])
        .with_ability(
            Ability::triggered(
            // Rule 508.3e. The attacking player is the active player.
            Trigger::AttacksPlayer { attacker: Who::Any, defender: Who::EnchantedPlayer }, vec![TargetSpec::permanent()], Effect::ForEachPlayer {
                players: PlayerRef::ActivePlayer,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::ChoiceOf(vec![
                        Effect::Tap(Objects::Target(0)),
                        Effect::Untap(Objects::Target(0)),
                    ])),
                }),
            })
.targets_chosen_by(PlayerRef::ActivePlayer)
            .with_text("Whenever a player attacks enchanted player with one or more creatures, that attacking player may tap or untap target permanent of their choice."),
        )
}
