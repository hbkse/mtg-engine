use crate::helpers::*;
use crate::ids::SCUTTLING_BUTLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Scuttling Butler: At the beginning of combat on your turn, if you control two or more multicolored permanents, this creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCUTTLING_BUTLER,
        "Scuttling Butler",
        "{3}",
        &["Construct"],
        4,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            control_at_least(ObjectFilter::permanent().multicolored(), 2),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::DoubleStrike),
        )
        .with_text("At the beginning of combat on your turn, if you control two or more multicolored permanents, this creature gains double strike until end of turn."),
    )
}
