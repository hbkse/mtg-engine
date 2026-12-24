use crate::helpers::*;
use crate::ids::NEARHEATH_CHAPLAIN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Nearheath Chaplain: Lifelink
// {2}{W}, Exile this card from your graveyard: Create two 1/1 white Spirit creature tokens with flying. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEARHEATH_CHAPLAIN,
        "Nearheath Chaplain",
        "{3}{W}",
        &["Human", "Cleric"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        from_graveyard(
            vec![mana("{2}{W}"), Cost::ExileThis],
            vec![],
            Effect::create_tokens(token("soi", token_ids::SPIRIT_1_1_WHITE_FLYING), 2),
            true,
        )
        .with_text("{2}{W}, Exile this card from your graveyard: Create two 1/1 white Spirit creature tokens with flying. Activate only as a sorcery."),
    )
}
