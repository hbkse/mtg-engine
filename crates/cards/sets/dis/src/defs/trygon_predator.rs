use crate::helpers::*;
use crate::ids::TRYGON_PREDATOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Trygon Predator: Flying. Whenever this creature deals combat damage to a player, you may destroy target artifact or enchantment that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRYGON_PREDATOR,
        "Trygon Predator",
        "{1}{G}{U}",
        &["Beast"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![
            TargetSpec::object(artifact_or_enchantment().triggering_player_controls()),
        ],
        Effect::Optional {
            effect: Box::new(Effect::Destroy(Objects::Target(0))),
        },
    ).with_text("Whenever this creature deals combat damage to a player, you may destroy target artifact or enchantment that player controls."))
}
