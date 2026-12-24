use crate::helpers::*;
use crate::ids::WIREWOOD_HIVEMASTER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wirewood Hivemaster: Whenever another nontoken Elf enters, you may create a 1/1 green Insect creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WIREWOOD_HIVEMASTER,
        "Wirewood Hivemaster",
        "{1}{G}",
        &["Elf"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(of_type("Elf").token(false).other()),
            vec![],
            may(Effect::create_tokens(
                token("lgn", token_ids::INSECT_1_1_GREEN),
                1,
            )),
        )
        .with_text("Whenever another nontoken Elf enters, you may create a 1/1 green Insect creature token."),
    )
}
