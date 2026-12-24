use crate::ids::LIGHTWIELDER_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lightwielder Paladin: First strike (This creature deals combat damage before creatures without first strike.)
// Whenever this creature deals combat damage to a player, you may exile target black or red permanent that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTWIELDER_PALADIN,
        "Lightwielder Paladin",
        "{3}{W}{W}",
        &["Human", "Knight"],
        4,
        4,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        // "You may" is about the exile: the target is required (115.1).
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .color(Color::Black)
                    .color(Color::Red)
                    .triggering_player_controls(),
            )],
            Effect::Optional {
                effect: Box::new(Effect::exile(Objects::Target(0))),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may exile target black or red permanent that player controls."),
    )
}
