use crate::helpers::*;
use crate::ids::FAIRGROUNDS_PATROL;
use crate::token_ids;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fairgrounds Patrol: {1}{W}, Exile this card from your graveyard: Create a 1/1 colorless Thopter artifact creature token with flying. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAIRGROUNDS_PATROL,
        "Fairgrounds Patrol",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        from_graveyard(
            vec![mana("{1}{W}"), Cost::ExileThis],
            vec![],
            Effect::create_tokens(token("mh2", token_ids::THOPTER_1_1_COLORLESS), 1),
            true,
        )
        .with_text("{1}{W}, Exile this card from your graveyard: Create a 1/1 colorless Thopter artifact creature token with flying. Activate only as a sorcery."),
    )
}
