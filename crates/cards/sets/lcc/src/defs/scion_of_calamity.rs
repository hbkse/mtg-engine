use crate::helpers::*;
use crate::ids::SCION_OF_CALAMITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Scion of Calamity: Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
// Whenever this creature deals combat damage to a player, destroy target artifact or enchantment that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCION_OF_CALAMITY,
        "Scion of Calamity",
        "{3}{G}{G}",
        &["Dinosaur"],
        5,
        5,
    )
    .with_ability(Ability::myriad())
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                artifact_or_enchantment().triggering_player_controls(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Whenever this creature deals combat damage to a player, destroy target artifact or enchantment that player controls."),
    )
}
