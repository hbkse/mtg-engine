use crate::helpers::*;
use crate::ids::GUARDIAN_OF_GHIRAPUR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Guardian of Ghirapur: Flying
// When this creature enters, exile up to one other target creature or artifact you control. Return it to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_OF_GHIRAPUR,
        "Guardian of Ghirapur",
        "{2}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_creature().you_control().other()).optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            ]),
        )
        .with_text("When this creature enters, exile up to one other target creature or artifact you control. Return it to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
