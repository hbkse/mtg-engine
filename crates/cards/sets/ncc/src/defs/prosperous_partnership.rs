use crate::helpers::*;
use crate::ids::PROSPEROUS_PARTNERSHIP;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Prosperous Partnership: When this enchantment enters, create two 1/1 green and white Citizen creature tokens.
// Tap three untapped creatures you control: Create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        PROSPEROUS_PARTNERSHIP,
        "Prosperous Partnership",
        "{1}{R}{W}",
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN),
            2,
        ))
        .with_text(
            "When this enchantment enters, create two 1/1 green and white Citizen creature tokens.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(creatures_you_control().tapped(false), 3)],
            vec![],
            Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
        )
        .with_text("Tap three untapped creatures you control: Create a Treasure token."),
    )
}
