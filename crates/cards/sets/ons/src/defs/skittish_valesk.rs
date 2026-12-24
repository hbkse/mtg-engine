use crate::ids::SKITTISH_VALESK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Skittish Valesk: At the beginning of your upkeep, flip a coin. If you lose the flip, turn this creature face down.
// Morph {5}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKITTISH_VALESK,
        "Skittish Valesk",
        "{6}{R}",
        &["Beast"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::flip_coin(None, Some(Effect::TurnFaceDown(Objects::This))),
        )
        .with_text("At the beginning of your upkeep, flip a coin. If you lose the flip, turn this creature face down."),
    )
    .with_ability(Ability::morph("{5}{R}"))
}
