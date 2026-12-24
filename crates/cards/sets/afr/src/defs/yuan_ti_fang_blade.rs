use crate::ids::YUAN_TI_FANG_BLADE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Yuan-Ti Fang-Blade: Deathtouch
// Whenever this creature deals combat damage to a player, venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YUAN_TI_FANG_BLADE,
        "Yuan-Ti Fang-Blade",
        "{2}{B}",
        &["Snake", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::venture(),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, venture into the dungeon.",
        ),
    )
}
