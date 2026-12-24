use crate::helpers::*;
use crate::ids::LEDEV_CHAMPION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Ledev Champion: Whenever this creature attacks, you may tap any number of untapped creatures you control. This creature gets +1/+1 until end of turn for each creature tapped this way.
// {3}{G}{W}: Create a 1/1 white Soldier creature token with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEDEV_CHAMPION,
        "Ledev Champion",
        "{1}{G}{W}",
        &["Elf", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::TapAnyNumber {
                filter: creatures_you_control(),
            }.named("tapped"),
            Effect::Pump {
                what: Objects::This,
                power: Amount::named("tapped"),
                toughness: Amount::named("tapped"),
            },
        ]))
        .with_text("Whenever this creature attacks, you may tap any number of untapped creatures you control. This creature gets +1/+1 until end of turn for each creature tapped this way."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}{W}")],
            vec![],
            Effect::create_tokens(token("grn", token_ids::SOLDIER_1_1_WHITE_LIFELINK), 1),
        )
        .with_text("{3}{G}{W}: Create a 1/1 white Soldier creature token with lifelink."),
    )
}
