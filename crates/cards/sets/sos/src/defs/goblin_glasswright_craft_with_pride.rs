use crate::helpers::*;
use crate::ids::GOBLIN_GLASSWRIGHT_CRAFT_WITH_PRIDE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Goblin Glasswright: This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Craft with Pride: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_GLASSWRIGHT_CRAFT_WITH_PRIDE,
        "Goblin Glasswright",
        "{1}{R}",
        &["Goblin", "Sorcerer"],
        2,
        2,
    )
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(
            GOBLIN_GLASSWRIGHT_CRAFT_WITH_PRIDE,
            "Craft with Pride",
            "{R}",
        )
        .spell(
            vec![],
            Effect::create_tokens(token("sos", token_ids::TREASURE), 1),
        ),
    )
}
