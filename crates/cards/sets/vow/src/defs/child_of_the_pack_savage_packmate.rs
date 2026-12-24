use crate::helpers::*;
use crate::ids::CHILD_OF_THE_PACK_SAVAGE_PACKMATE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Child of the Pack: {2}{R}{G}: Create a 2/2 green Wolf creature token.
// Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Savage Packmate: Trample
// Other creatures you control get +1/+0.
// Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHILD_OF_THE_PACK_SAVAGE_PACKMATE,
        "Child of the Pack",
        "{2}{R}{G}",
        &["Human", "Werewolf"],
        2,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}{G}")],
            vec![],
            Effect::create_tokens(token("vow", token_ids::WOLF_2_2_GREEN), 1),
        )
        .with_text("{2}{R}{G}: Create a 2/2 green Wolf creature token."),
    )
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            CHILD_OF_THE_PACK_SAVAGE_PACKMATE,
            "Savage Packmate",
            "",
            &["Werewolf"],
            5,
            5,
        )
        .with_color_indicator(&[Color::Red, Color::Green])
        .with_keywords(&[Trample])
        .with_ability(Ability::anthem(creatures_you_control().other(), 1, 0))
        .with_ability(Ability::nightbound()),
    )
}
