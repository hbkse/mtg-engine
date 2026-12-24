use crate::helpers::*;
use crate::ids::JUNGLEBORN_PIONEER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jungleborn Pioneer: When this creature enters, create a 1/1 blue Merfolk creature token with hexproof. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUNGLEBORN_PIONEER,
        "Jungleborn Pioneer",
        "{2}{G}",
        &["Merfolk", "Scout"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("rix", token_ids::MERFOLK_1_1_BLUE_HEXPROOF),
            1,
        ))
        .with_text(
            "When this creature enters, create a 1/1 blue Merfolk creature token with hexproof.",
        ),
    )
}
