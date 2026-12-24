use crate::helpers::*;
use crate::ids::ELFSWORN_GIANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Elfsworn Giant: Reach. Landfall — Whenever a land you control enters, create a 1/1 green Elf Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELFSWORN_GIANT,
        "Elfsworn Giant",
        "{3}{G}{G}",
        &["Giant"],
        5,
        3,
    )
    .with_keywords(&[Reach])
    .with_ability(Ability::triggered(
        landfall(),
        vec![],
        Effect::create_tokens(
            token("fdn", token_ids::ELF_WARRIOR_1_1_GREEN),
            1,
        ),
    ).with_text("Landfall — Whenever a land you control enters, create a 1/1 green Elf Warrior creature token."))
}
