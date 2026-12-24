use crate::helpers::*;
use crate::ids::DON_LEO_PROBLEM_SOLVERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Don & Leo, Problem Solvers: Vigilance
// At the beginning of your end step, exile up to one target artifact you control and up to one target creature you control. Then return them to the battlefield under their owners' control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DON_LEO_PROBLEM_SOLVERS,
        "Don & Leo, Problem Solvers",
        "{3}{W/U}{W/U}",
        &["Mutant", "Ninja", "Turtle"],
        4,
        6,
    )
    .legendary()
    .with_ability(Ability::Keyword(Keyword::Vigilance))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                )
                .optional(),
                TargetSpec::object(creatures_you_control())
                    .optional()
                    .separate_word(),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::EachTarget).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("At the beginning of your end step, exile up to one target artifact you control and up to one target creature you control. Then return them to the battlefield under their owners' control."),
    )
}
