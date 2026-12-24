use crate::helpers::*;
use crate::ids::IMPERIOUS_PERFECT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Imperious Perfect: Other Elves you control get +1/+1. {G}, {T}: Create a 1/1 green Elf Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPERIOUS_PERFECT,
        "Imperious Perfect",
        "{2}{G}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Elf")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{G}").unwrap()), Cost::Tap],
            vec![],
            Effect::create_tokens(token("fdn", token_ids::ELF_WARRIOR_1_1_GREEN), 1),
        )
        .with_text("{G}, {T}: Create a 1/1 green Elf Warrior creature token."),
    )
}
