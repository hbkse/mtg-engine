use crate::helpers::*;
use crate::ids::DAYBREAK_RANGER_NIGHTFALL_PREDATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Daybreak Ranger: {T}: This creature deals 2 damage to target creature with flying.
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Nightfall Predator: {R}, {T}: This creature fights target creature. (Each deals damage equal to its power to the other.)
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAYBREAK_RANGER_NIGHTFALL_PREDATOR,
        "Daybreak Ranger",
        "{2}{G}",
        &["Human", "Archer", "Ranger", "Werewolf"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::damage(2, 0),
        )
        .with_text("{T}: This creature deals 2 damage to target creature with flying."),
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            DAYBREAK_RANGER_NIGHTFALL_PREDATOR,
            "Nightfall Predator",
            "",
            &["Werewolf"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(
            Ability::activated(
                vec![mana("{R}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Fight {
                    a: Objects::This,
                    b: Objects::Target(0),
                },
            )
            .with_text("{R}, {T}: This creature fights target creature."),
        )
        .with_ability(werewolf_transform_back()),
    )
}
