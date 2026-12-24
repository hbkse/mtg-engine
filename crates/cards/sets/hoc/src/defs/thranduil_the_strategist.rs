use crate::helpers::*;
use crate::ids::THRANDUIL_THE_STRATEGIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Thranduil the Strategist: Other Elves you control have "{T}: Add {G} or {U}."
// Landfall — Whenever a land you control enters, create a 1/1 green Elf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRANDUIL_THE_STRATEGIST,
        "Thranduil the Strategist",
        "{3}{G}{U}",
        &["Elf", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .subtype("Elf")
            .you_control()
            .other(),
        ability: Box::new(Ability::tap_for_mana_of_choice(&[
            ManaType::Green,
            ManaType::Blue,
        ])),
    }))
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::create_tokens(token("hob", token_ids::ELF_1_1_GREEN), 1),
        )
        .with_text(
            "Landfall — Whenever a land you control enters, create a 1/1 green Elf creature token.",
        ),
    )
}
