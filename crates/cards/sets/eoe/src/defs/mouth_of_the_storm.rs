use crate::helpers::*;
use crate::ids::MOUTH_OF_THE_STORM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Mouth of the Storm: Flying
// Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// When this creature enters, creatures your opponents control get -3/-0 until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOUTH_OF_THE_STORM,
        "Mouth of the Storm",
        "{6}{U}",
        &["Elemental"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::when_enters(Effect::UntilYourNextTurn(Box::new(Effect::Pump {
            what: Objects::Matching(opponents_creatures()),
            power: Amount::Fixed(-3),
            toughness: Amount::Fixed(0),
        })))
        .with_text(
            "When this creature enters, creatures your opponents control get -3/-0 until your next turn.",
        ),
    )
}
