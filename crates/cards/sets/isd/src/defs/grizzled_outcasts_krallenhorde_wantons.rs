use crate::helpers::*;
use crate::ids::GRIZZLED_OUTCASTS_KRALLENHORDE_WANTONS;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Grizzled Outcasts: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Krallenhorde Wantons: At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIZZLED_OUTCASTS_KRALLENHORDE_WANTONS,
        "Grizzled Outcasts",
        "{4}{G}",
        &["Human", "Werewolf"],
        4,
        4,
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            GRIZZLED_OUTCASTS_KRALLENHORDE_WANTONS,
            "Krallenhorde Wantons",
            "",
            &["Werewolf"],
            7,
            7,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(werewolf_transform_back()),
    )
}
