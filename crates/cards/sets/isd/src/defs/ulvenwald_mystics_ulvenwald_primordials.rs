use crate::helpers::*;
use crate::ids::ULVENWALD_MYSTICS_ULVENWALD_PRIMORDIALS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Ulvenwald Mystics: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Ulvenwald Primordials: {G}: Regenerate this creature.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULVENWALD_MYSTICS_ULVENWALD_PRIMORDIALS,
        "Ulvenwald Mystics",
        "{2}{G}{G}",
        &["Human", "Shaman", "Werewolf"],
        3,
        3,
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            ULVENWALD_MYSTICS_ULVENWALD_PRIMORDIALS,
            "Ulvenwald Primordials",
            "",
            &["Werewolf"],
            5,
            5,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(
            Ability::activated(vec![mana("{G}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{G}: Regenerate this creature."),
        )
        .with_ability(werewolf_transform_back()),
    )
}
