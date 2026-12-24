use crate::helpers::*;
use crate::ids::ICATIAN_CRIER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Icatian Crier: {1}{W}, {T}, Discard a card: Create two 1/1 white Citizen creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICATIAN_CRIER,
        "Icatian Crier",
        "{2}{W}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::create_tokens(token("tsp", token_ids::CITIZEN_1_1_WHITE), 2),
        )
        .with_text("{1}{W}, {T}, Discard a card: Create two 1/1 white Citizen creature tokens."),
    )
}
