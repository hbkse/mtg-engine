use crate::helpers::*;
use crate::ids::UNSTABLE_HULK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Unstable Hulk: Morph {3}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, it gets +6/+6 and gains trample until end of turn. You skip your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNSTABLE_HULK,
        "Unstable Hulk",
        "{1}{R}{R}",
        &["Goblin", "Mutant"],
        2,
        2,
    )
    .with_ability(Ability::morph("{3}{R}{R}"))
    .with_ability(when_turned_face_up(
        vec![],
        Effect::seq(vec![
            pump_and_grant(Objects::This, 6, 6, Keyword::Trample),
            Effect::SkipTurns {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        ]),
        "When this creature is turned face up, it gets +6/+6 and gains trample until end of turn. You skip your next turn.",
    ))
}
