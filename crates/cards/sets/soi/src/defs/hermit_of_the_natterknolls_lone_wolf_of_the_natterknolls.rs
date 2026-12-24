use crate::helpers::*;
use crate::ids::HERMIT_OF_THE_NATTERKNOLLS_LONE_WOLF_OF_THE_NATTERKNOLLS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Hermit of the Natterknolls: Whenever an opponent casts a spell during your turn, draw a card.
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Lone Wolf of the Natterknolls: Whenever an opponent casts a spell during your turn, draw two cards.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
fn opponent_casts_on_your_turn(n: i32, text: &str) -> Ability {
    // "During your turn": the controller's turn when the spell is cast.
    Ability::triggered_if(
        Trigger::casts(Who::Opponent, ObjectFilter::spell()),
        Condition::YourTurn,
        vec![],
        Effect::draw(n),
    )
    .with_text(text)
}

pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERMIT_OF_THE_NATTERKNOLLS_LONE_WOLF_OF_THE_NATTERKNOLLS,
        "Hermit of the Natterknolls",
        "{2}{G}",
        &["Human", "Werewolf"],
        2,
        3,
    )
    .with_ability(opponent_casts_on_your_turn(
        1,
        "Whenever an opponent casts a spell during your turn, draw a card.",
    ))
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            HERMIT_OF_THE_NATTERKNOLLS_LONE_WOLF_OF_THE_NATTERKNOLLS,
            "Lone Wolf of the Natterknolls",
            "",
            &["Werewolf"],
            3,
            5,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(opponent_casts_on_your_turn(
            2,
            "Whenever an opponent casts a spell during your turn, draw two cards.",
        ))
        .with_ability(werewolf_transform_back()),
    )
}
