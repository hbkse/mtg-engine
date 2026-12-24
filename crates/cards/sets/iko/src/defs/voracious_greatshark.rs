use crate::ids::VORACIOUS_GREATSHARK;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Voracious Greatshark: Flash. When this creature enters, counter target artifact or creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VORACIOUS_GREATSHARK,
        "Voracious Greatshark",
        "{3}{U}{U}",
        &["Shark"],
        5,
        4,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::spell().any_type(&[Artifact, Creature]),
            )],
            Effect::counter(0),
        )
        .with_text("When this creature enters, counter target artifact or creature spell."),
    )
}
