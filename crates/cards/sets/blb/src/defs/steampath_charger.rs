use crate::ids::STEAMPATH_CHARGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Steampath Charger: Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// When this creature dies, it deals 1 damage to target player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEAMPATH_CHARGER,
        "Steampath Charger",
        "{1}{R}",
        &["Lizard", "Warlock"],
        2,
        1,
    )
    .offspring("{2}")
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::player()],
            Effect::damage(1, 0),
        )
        .with_text("When this creature dies, it deals 1 damage to target player."),
    )
}
