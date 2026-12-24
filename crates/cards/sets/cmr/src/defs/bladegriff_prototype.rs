use crate::helpers::*;
use crate::ids::BLADEGRIFF_PROTOTYPE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Bladegriff Prototype: Flying
// Whenever this creature deals combat damage to a player, destroy target nonland permanent of that player's choice that one of your opponents controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADEGRIFF_PROTOTYPE,
        "Bladegriff Prototype",
        "{5}",
        &["Griffin"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rules 603.3d / 601.2c: that player chooses the target; "your" is
        // still this ability's controller.
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                nonland_permanent().opponent_controls(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .targets_chosen_by(PlayerRef::Triggering)
        .with_text("Whenever this creature deals combat damage to a player, destroy target nonland permanent of that player's choice that one of your opponents controls."),
    )
}
