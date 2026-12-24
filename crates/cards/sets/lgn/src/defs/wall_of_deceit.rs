use crate::helpers::*;
use crate::ids::WALL_OF_DECEIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wall of Deceit: Defender (This creature can't attack.)
// {3}: Turn this creature face down.
// Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_DECEIT, "Wall of Deceit", "{1}{U}", &["Wall"], 0, 5)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                Effect::TurnFaceDown(Objects::This),
            )
            .with_text("{3}: Turn this creature face down."),
        )
        .with_ability(Ability::morph("{U}"))
}
