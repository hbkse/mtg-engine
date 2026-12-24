use crate::helpers::*;
use crate::ids::ASSEMBLY_SPECIALIST;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Assembly Specialist: When this creature enters, create a 1/1 colorless Borg artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASSEMBLY_SPECIALIST,
        "Assembly Specialist",
        "{1}{W}",
        &["Borg"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("trk", token_ids::BORG), 1)).with_text(
            "When this creature enters, create a 1/1 colorless Borg artifact creature token.",
        ),
    )
}
