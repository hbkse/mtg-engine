use crate::helpers::*;
use crate::ids::LLANOWAR_MENTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Llanowar Mentor: {G}, {T}, Discard a card: Create a 1/1 green Elf Druid creature token named Llanowar Elves. It has "{T}: Add {G}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_MENTOR,
        "Llanowar Mentor",
        "{G}",
        &["Elf", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::create_tokens(token("tsr", token_ids::LLANOWAR_ELVES), 1),
        )
        .with_text("{G}, {T}, Discard a card: Create a 1/1 green Elf Druid creature token named Llanowar Elves. It has \"{T}: Add {G}.\""),
    )
}
