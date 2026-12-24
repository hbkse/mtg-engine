use crate::helpers::*;
use crate::ids::PLUMECREED_ESCORT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Plumecreed Escort: Flash
// Flying
// When this creature enters, target creature you control gains hexproof until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLUMECREED_ESCORT,
        "Plumecreed Escort",
        "{1}{U}",
        &["Bird", "Scout"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
        )
        .with_text("When this creature enters, target creature you control gains hexproof until end of turn."),
    )
}
