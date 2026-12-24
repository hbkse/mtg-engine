use crate::helpers::*;
use crate::ids::DAUNTLESS_CATHAR;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dauntless Cathar: {1}{W}, Exile this card from your graveyard: Create a 1/1 white Spirit creature token with flying. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUNTLESS_CATHAR,
        "Dauntless Cathar",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        from_graveyard(
            vec![mana("{1}{W}"), mtg_engine_core::ability::Cost::ExileThis],
            vec![],
            Effect::create_tokens(token("soi", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
            true,
        )
        .with_text("{1}{W}, Exile this card from your graveyard: Create a 1/1 white Spirit creature token with flying. Activate only as a sorcery."),
    )
}
