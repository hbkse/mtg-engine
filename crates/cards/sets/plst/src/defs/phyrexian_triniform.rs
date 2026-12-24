use crate::helpers::*;
use crate::ids::PHYREXIAN_TRINIFORM;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Phyrexian Triniform: When this creature dies, create three 3/3 colorless Phyrexian Golem artifact creature tokens.
// Encore {12} ({12}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_TRINIFORM,
        "Phyrexian Triniform",
        "{9}",
        &["Phyrexian", "Golem"],
        9,
        9,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("cmr", token_ids::PHYREXIAN_GOLEM),
            3,
        ))
        .with_text("When this creature dies, create three 3/3 colorless Phyrexian Golem artifact creature tokens."),
    )
    .with_ability(Ability::encore("{12}"))
}
