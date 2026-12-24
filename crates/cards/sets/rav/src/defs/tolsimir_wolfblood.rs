use crate::helpers::*;
use crate::ids::TOLSIMIR_WOLFBLOOD;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Tolsimir Wolfblood: Other green creatures you control get +1/+1.
// Other white creatures you control get +1/+1.
// {T}: Create Voja, a legendary 2/2 green and white Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOLSIMIR_WOLFBLOOD,
        "Tolsimir Wolfblood",
        "{4}{G}{W}",
        &["Elf", "Warrior"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::anthem(
        creatures_you_control().other().color(Color::Green),
        1,
        1,
    ))
    .with_ability(Ability::anthem(
        creatures_you_control().other().color(Color::White),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::create_tokens(token("rav", token_ids::VOJA), 1),
        )
        .with_text("{T}: Create Voja, a legendary 2/2 green and white Wolf creature token."),
    )
}
