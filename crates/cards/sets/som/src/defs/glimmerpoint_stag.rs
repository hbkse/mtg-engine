use crate::helpers::*;
use crate::ids::GLIMMERPOINT_STAG;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glimmerpoint Stag: Vigilance
// When this creature enters, exile another target permanent. Return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLIMMERPOINT_STAG,
        "Glimmerpoint Stag",
        "{2}{W}{W}",
        &["Elk"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::permanent().other())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 603.7c: the exiled card, fixed now.
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            ]),
        )
        .with_text("When this creature enters, exile another target permanent. Return that card to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
