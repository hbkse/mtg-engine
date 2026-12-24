use crate::helpers::*;
use crate::ids::IRREGULAR_COHORT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Irregular Cohort: Changeling (This card is every creature type.)
// When this creature enters, create a 2/2 colorless Shapeshifter creature token with changeling.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRREGULAR_COHORT,
        "Irregular Cohort",
        "{2}{W}{W}",
        &["Shapeshifter"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Changeling])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("mh1", token_ids::SHAPESHIFTER_2_2_COLORLESS),
            1,
        ))
        .with_text("When this creature enters, create a 2/2 colorless Shapeshifter creature token with changeling."),
    )
}
