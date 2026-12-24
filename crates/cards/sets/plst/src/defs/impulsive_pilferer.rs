use crate::helpers::*;
use crate::ids::IMPULSIVE_PILFERER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Impulsive Pilferer: When this creature dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Encore {3}{R} ({3}{R}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPULSIVE_PILFERER,
        "Impulsive Pilferer",
        "{R}",
        &["Goblin", "Pirate"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("cmr", token_ids::TREASURE), 1))
            .with_text("When this creature dies, create a Treasure token."),
    )
    .with_ability(Ability::encore("{3}{R}"))
}
