use crate::helpers::*;
use crate::ids::SPLIT_DECISION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Split Decision: Will of the council — Choose target instant or sorcery spell. Starting with you, each player votes for denial or duplication. If denial gets more votes, counter the spell. If duplication gets more votes or the vote is tied, copy the spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPLIT_DECISION, "Split Decision", "{1}{U}").spell(
        vec![TargetSpec::object(instant_or_sorcery_spell())],
        Effect::seq(vec![
            Effect::vote(&["denial", "duplication"]),
            Effect::If {
                condition: Condition::more_votes(0, 1),
                then: Box::new(Effect::counter(0)),
                otherwise: Some(Box::new(Effect::copy_spell(0))),
            },
        ]),
    )
}
