use crate::helpers::*;
use crate::ids::AMBASSADOR_OAK;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ambassador Oak: When this creature enters, create a 1/1 green Elf Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMBASSADOR_OAK,
        "Ambassador Oak",
        "{3}{G}",
        &["Treefolk", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("mor", token_ids::ELF_WARRIOR_1_1_GREEN), 1),
        )
        .with_text("When this creature enters, create a 1/1 green Elf Warrior creature token."),
    )
}
