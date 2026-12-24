use crate::ids::TWO_HEADED_HUNTER_TWICE_THE_RAGE;
use mtg_engine_core::ability::Keyword::{DoubleStrike, Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Two-Headed Hunter: Menace (This creature can't be blocked except by two or more creatures.)
// // Twice the Rage: Target creature gains double strike until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWO_HEADED_HUNTER_TWICE_THE_RAGE,
        "Two-Headed Hunter",
        "{4}{R}",
        &["Giant"],
        5,
        4,
    )
    .with_keywords(&[Menace])
    .with_adventure(
        CardDefinition::instant(TWO_HEADED_HUNTER_TWICE_THE_RAGE, "Twice the Rage", "{1}{R}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), DoubleStrike),
            ),
    )
}
