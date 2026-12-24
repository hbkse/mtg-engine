use crate::helpers::*;
use crate::ids::FINCH_FORMATION;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Finch Formation: Offspring {3} (You may pay an additional {3} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// Flying
// When this creature enters, target creature you control gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FINCH_FORMATION,
        "Finch Formation",
        "{2}{U}",
        &["Bird", "Scout"],
        2,
        2,
    )
    .offspring("{3}")
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::gain_keyword(Objects::Target(0), Flying),
        )
        .with_text("When this creature enters, target creature you control gains flying until end of turn."),
    )
}
