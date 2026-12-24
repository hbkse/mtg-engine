use crate::helpers::*;
use crate::ids::SELESNYA_GUILDMAGE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Selesnya Guildmage: {3}{G}: Create a 1/1 green Saproling creature token.
// {3}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELESNYA_GUILDMAGE,
        "Selesnya Guildmage",
        "{G/W}{G/W}",
        &["Elf", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![],
            Effect::create_tokens(token("rav", token_ids::SAPROLING), 1),
        )
        .with_text("{3}{G}: Create a 1/1 green Saproling creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}")],
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("{3}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
