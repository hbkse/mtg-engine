use crate::helpers::*;
use crate::ids::DINOTOMATON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dinotomaton: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature enters, target creature you control gains menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DINOTOMATON,
        "Dinotomaton",
        "{3}{R}",
        &["Dinosaur", "Gnome"],
        4,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Menace),
        )
        .with_text("When this creature enters, target creature you control gains menace until end of turn."),
    )
}
