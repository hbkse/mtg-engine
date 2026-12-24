use crate::helpers::*;
use crate::ids::SCRAPWORK_COHORT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Scrapwork Cohort: When this creature enters, create a 1/1 colorless Soldier artifact creature token.
// Unearth {2}{W} ({2}{W}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCRAPWORK_COHORT,
        "Scrapwork Cohort",
        "{4}",
        &["Soldier"],
        3,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("bro", token_ids::SOLDIER_1_1_COLORLESS),
            1,
        ))
        .with_text(
            "When this creature enters, create a 1/1 colorless Soldier artifact creature token.",
        ),
    )
    .with_ability(Ability::unearth("{2}{W}"))
}
