use crate::helpers::*;
use crate::ids::CHADICH_INVESTIGATOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cha'DIch Investigator: When this creature enters, create a 2/1 red Klingon Warrior creature token with haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHADICH_INVESTIGATOR,
        "Cha'DIch Investigator",
        "{4}{B}",
        &["Klingon", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("trk", token_ids::KLINGON_WARRIOR),
            1,
        ))
        .with_text("When this creature enters, create a 2/1 red Klingon Warrior creature token with haste."),
    )
}
