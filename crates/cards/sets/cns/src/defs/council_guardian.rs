use crate::helpers::*;
use crate::ids::COUNCIL_GUARDIAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;

// Council Guardian: Will of the council — When this creature enters, starting with you, each player votes for blue, black, red, or green. This creature gains protection from each color with the most votes or tied for most votes.
pub fn card() -> CardDefinition {
    let gains = |color| Effect::Continuous {
        what: Objects::This,
        kind: ContinuousEffectKind::GainAbility(Box::new(protection_from(color))),
        until_end_of_turn: false,
    };
    CardDefinition::creature(
        COUNCIL_GUARDIAN,
        "Council Guardian",
        "{5}{W}",
        &["Giant", "Soldier"],
        5,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::vote_for_color(&[Color::Blue, Color::Black, Color::Red, Color::Green]),
            Effect::when(Condition::most_votes(0), gains(Color::Blue)),
            Effect::when(Condition::most_votes(1), gains(Color::Black)),
            Effect::when(Condition::most_votes(2), gains(Color::Red)),
            Effect::when(Condition::most_votes(3), gains(Color::Green)),
        ]))
        .with_text("Will of the council — When this creature enters, starting with you, each player votes for blue, black, red, or green. This creature gains protection from each color with the most votes or tied for most votes."),
    )
}
