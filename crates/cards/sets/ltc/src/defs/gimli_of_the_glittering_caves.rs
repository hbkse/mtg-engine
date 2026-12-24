use crate::helpers::*;
use crate::ids::GIMLI_OF_THE_GLITTERING_CAVES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};

// Gimli of the Glittering Caves: Double strike
// Whenever another legendary creature you control enters, put a +1/+1 counter on Gimli.
// Whenever Gimli deals combat damage to a player, create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIMLI_OF_THE_GLITTERING_CAVES,
        "Gimli of the Glittering Caves",
        "{2}{R}",
        &["Dwarf", "Warrior"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                creatures_you_control()
                    .supertype(Supertype::Legendary)
                    .other(),
            ),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text(
            "Whenever another legendary creature you control enters, put a +1/+1 counter on Gimli.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::create_tokens(token("ltc", token_ids::TREASURE), 1),
        )
        .with_text("Whenever Gimli deals combat damage to a player, create a Treasure token."),
    )
}
