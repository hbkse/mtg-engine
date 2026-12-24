use crate::helpers::*;
use crate::ids::CONCLAVE_GUILDMAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Conclave Guildmage: {G}, {T}: Creatures you control gain trample until end of turn.
// {5}{W}, {T}: Create a 2/2 green and white Elf Knight creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONCLAVE_GUILDMAGE,
        "Conclave Guildmage",
        "{G}{W}",
        &["Elf", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![],
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
        )
        .with_text("{G}, {T}: Creatures you control gain trample until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{W}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("grn", token_ids::ELF_KNIGHT), 1),
        )
        .with_text(
            "{5}{W}, {T}: Create a 2/2 green and white Elf Knight creature token with vigilance.",
        ),
    )
}
