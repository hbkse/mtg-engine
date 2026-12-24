use crate::helpers::*;
use crate::ids::MYSIDIAN_ELDER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mysidian Elder: When this creature enters, create a 0/1 black Wizard creature token with "Whenever you cast a noncreature spell, this token deals 1 damage to each opponent."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYSIDIAN_ELDER,
        "Mysidian Elder",
        "{2}{R}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("fin", token_ids::WIZARD_0_1_BLACK), 1))
            .with_text("When this creature enters, create a 0/1 black Wizard creature token with \"Whenever you cast a noncreature spell, this token deals 1 damage to each opponent.\""),
    )
}
