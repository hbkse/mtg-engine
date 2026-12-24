use crate::ids::AURELIA_EXEMPLAR_OF_JUSTICE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Aurelia, Exemplar of Justice: Flying
// Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// At the beginning of combat on your turn, choose up to one target creature you control. Until end of turn, that creature gets +2/+0, gains trample if it's red, and gains vigilance if it's white.
pub fn card() -> CardDefinition {
    let is = |color| Condition::Matches {
        what: Objects::Target(0),
        filter: ObjectFilter::creature().color(color),
    };
    CardDefinition::creature(
        AURELIA_EXEMPLAR_OF_JUSTICE,
        "Aurelia, Exemplar of Justice",
        "{2}{R}{W}",
        &["Angel"],
        2,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::mentor())
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control().optional()],
            Effect::seq(vec![
                Effect::pump(0, 2, 0),
                Effect::when(
                    is(Color::Red),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                ),
                Effect::when(
                    is(Color::White),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
                ),
            ]),
        )
        .with_text("At the beginning of combat on your turn, choose up to one target creature you control. Until end of turn, that creature gets +2/+0, gains trample if it's red, and gains vigilance if it's white."),
    )
}
