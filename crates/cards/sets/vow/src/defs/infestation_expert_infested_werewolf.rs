use crate::helpers::*;
use crate::ids::INFESTATION_EXPERT_INFESTED_WEREWOLF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Infestation Expert: Whenever this creature enters or attacks, create a 1/1 green Insect creature token.
// Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Infested Werewolf: Whenever this creature enters or attacks, create two 1/1 green Insect creature tokens.
// Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    let enters_or_attacks =
        || Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]);
    CardDefinition::creature(
        INFESTATION_EXPERT_INFESTED_WEREWOLF,
        "Infestation Expert",
        "{4}{G}",
        &["Human", "Werewolf"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            enters_or_attacks(),
            vec![],
            Effect::create_tokens(token("vow", token_ids::INSECT_1_1_GREEN), 1),
        )
        .with_text("Whenever this creature enters or attacks, create a 1/1 green Insect creature token."),
    )
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            INFESTATION_EXPERT_INFESTED_WEREWOLF,
            "Infested Werewolf",
            "",
            &["Werewolf"],
            4,
            5,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(
            Ability::triggered(
                enters_or_attacks(),
                vec![],
                Effect::create_tokens(token("vow", token_ids::INSECT_1_1_GREEN), 2),
            )
            .with_text("Whenever this creature enters or attacks, create two 1/1 green Insect creature tokens."),
        )
        .with_ability(Ability::nightbound()),
    )
}
