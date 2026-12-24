use crate::helpers::*;
use crate::ids::WARBREAK_TRUMPETER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Warbreak Trumpeter: Morph {X}{X}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, create X 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARBREAK_TRUMPETER,
        "Warbreak Trumpeter",
        "{R}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(Ability::morph("{X}{X}{R}"))
    .with_ability(when_turned_face_up(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("lgn", token_ids::GOBLIN_1_1_RED),
            Amount::X,
        ),
        "When this creature is turned face up, create X 1/1 red Goblin creature tokens.",
    ))
}
