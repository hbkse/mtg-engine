use crate::helpers::*;
use crate::ids::MAGES_ATTENDANT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mage's Attendant: When this creature enters, create a 1/1 blue Wizard creature token with "{1}, Sacrifice this token: Counter target noncreature spell unless its controller pays {1}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGES_ATTENDANT,
        "Mage's Attendant",
        "{2}{W}",
        &["Cat", "Rogue"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("snc", token_ids::WIZARD_1_1_BLUE),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 blue Wizard creature token with \"{1}, Sacrifice this token: Counter target noncreature spell unless its controller pays {1}.\""),
    )
}
