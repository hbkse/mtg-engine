use crate::ids::BIRD_ADMIRER_WING_SHREDDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;

// Bird Admirer: Reach
// Daybound
// // Wing Shredder: Reach
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIRD_ADMIRER_WING_SHREDDER,
        "Bird Admirer",
        "{2}{G}",
        &["Human", "Archer", "Werewolf"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            BIRD_ADMIRER_WING_SHREDDER,
            "Wing Shredder",
            "",
            &["Werewolf"],
            3,
            5,
        )
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Keyword::Reach])
        .with_ability(Ability::nightbound()),
    )
}
