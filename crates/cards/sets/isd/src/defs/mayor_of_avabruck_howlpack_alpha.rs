use crate::helpers::*;
use crate::ids::MAYOR_OF_AVABRUCK_HOWLPACK_ALPHA;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Mayor of Avabruck: Other Human creatures you control get +1/+1.
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Howlpack Alpha: Each other creature you control that's a Werewolf or a Wolf gets +1/+1.
// At the beginning of your end step, create a 2/2 green Wolf creature token.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAYOR_OF_AVABRUCK_HOWLPACK_ALPHA,
        "Mayor of Avabruck",
        "{1}{G}",
        &["Human", "Advisor", "Werewolf"],
        1,
        1,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Human").other(),
        1,
        1,
    ))
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            MAYOR_OF_AVABRUCK_HOWLPACK_ALPHA,
            "Howlpack Alpha",
            "",
            &["Werewolf"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(Ability::anthem(
            creatures_you_control()
                .other()
                .subtype("Werewolf")
                .subtype("Wolf"),
            1,
            1,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::create_tokens(token("isd", token_ids::WOLF_2_2_GREEN), 1),
            )
            .with_text(
                "At the beginning of your end step, create a 2/2 green Wolf creature token.",
            ),
        )
        .with_ability(werewolf_transform_back()),
    )
}
