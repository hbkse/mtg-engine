use crate::helpers::*;
use crate::ids::WEAVER_OF_BLOSSOMS_BLOSSOM_CLAD_WEREWOLF;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::Color;

// Weaver of Blossoms: {T}: Add one mana of any color.
// Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Blossom-Clad Werewolf: {T}: Add two mana of any one color.
// Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEAVER_OF_BLOSSOMS_BLOSSOM_CLAD_WEREWOLF,
        "Weaver of Blossoms",
        "{2}{G}",
        &["Human", "Werewolf"],
        2,
        3,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            WEAVER_OF_BLOSSOMS_BLOSSOM_CLAD_WEREWOLF,
            "Blossom-Clad Werewolf",
            "",
            &["Werewolf"],
            3,
            4,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 2,
            }),
        ))
        .with_ability(Ability::nightbound()),
    )
}
