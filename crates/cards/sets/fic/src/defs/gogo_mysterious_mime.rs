use crate::ids::GOGO_MYSTERIOUS_MIME;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Gogo, Mysterious Mime: At the beginning of combat on your turn, you may have Gogo become a copy of another target creature you control until end of turn, except its name is Gogo, Mysterious Mime. If you do, Gogo and that creature each get +2/+0 and gain haste until end of turn and attack this turn if able.
pub fn card() -> CardDefinition {
    let both = || {
        Objects::Matching(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::attached_self(),
            ObjectFilter::permanent().among(Objects::Target(0)),
        ]))
    };
    CardDefinition::creature(
        GOGO_MYSTERIOUS_MIME,
        "Gogo, Mysterious Mime",
        "{3}{R}",
        &["Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control().other()],
            // Rule 608.2d: no choosing to do what's impossible, once Gogo
            // has left the battlefield.
            Effect::when(
                Condition::this_on_battlefield(),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::BecomeCopy {
                            what: Objects::This,
                            of: Objects::Target(0),
                            except: CopyExceptions {
                                name: Some("Gogo, Mysterious Mime".into()),
                                ..Default::default()
                            },
                            keep_this_ability: false,
                            until_end_of_turn: true,
                        },
                        Effect::call("both", both()),
                        Effect::pump(Objects::named("both"), 2, 0),
                        Effect::gain_keyword(Objects::named("both"), Keyword::Haste),
                        Effect::restrict(
                            Objects::named("both"),
                            Restriction::attacks_this_turn_if_able(),
                        ),
                    ])),
                },
            ),
        )
        .with_text("At the beginning of combat on your turn, you may have Gogo become a copy of another target creature you control until end of turn, except its name is Gogo, Mysterious Mime. If you do, Gogo and that creature each get +2/+0 and gain haste until end of turn and attack this turn if able."),
    )
}
