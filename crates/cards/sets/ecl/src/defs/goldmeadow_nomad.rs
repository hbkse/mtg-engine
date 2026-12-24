use crate::helpers::*;
use crate::ids::GOLDMEADOW_NOMAD;
use crate::token_ids;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Goldmeadow Nomad: {W}, Exile this card from your graveyard: Create a 1/1 green and white Kithkin creature token. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLDMEADOW_NOMAD,
        "Goldmeadow Nomad",
        "{W}",
        &["Kithkin", "Scout"],
        1,
        2,
    )
    .with_ability(
        from_graveyard(
            vec![mana("{W}"), Cost::ExileThis],
            vec![],
            Effect::create_tokens(token("ecl", token_ids::KITHKIN), 1),
            true,
        )
        .with_text("{W}, Exile this card from your graveyard: Create a 1/1 green and white Kithkin creature token. Activate only as a sorcery."),
    )
}
