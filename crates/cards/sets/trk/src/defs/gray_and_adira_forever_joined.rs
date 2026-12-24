use crate::helpers::*;
use crate::ids::GRAY_AND_ADIRA_FOREVER_JOINED;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Gray and Adira, Forever Joined: At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a token that's a copy of target creature you control, except it isn't legendary. It gains haste until end of turn. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAY_AND_ADIRA_FOREVER_JOINED,
        "Gray and Adira, Forever Joined",
        "{2}{U/R}{U/R}",
        &["Trill", "Human", "Officer"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            Condition::happened_this_turn(EventFilter::cast(Who::You, noncreature_spell())),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                token_copy(
                    Objects::Target(0),
                    CopyExceptions {
                        not_legendary: true,
                        ..Default::default()
                    },
                ).named("created"),
                Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
                at_next_end_step(Effect::sacrifice(Objects::named("created"))),
            ]),
        )
        .with_text("At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a token that's a copy of target creature you control, except it isn't legendary. It gains haste until end of turn. Sacrifice it at the beginning of the next end step."),
    )
}
