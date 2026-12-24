use crate::helpers::*;
use crate::ids::MISTER_FANTASTIC;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Mister Fantastic: Reach, vigilance
// At the beginning of combat on your turn, if you've cast a noncreature spell this turn, draw a card.
// {R}{G}{W}{U}, {T}: Copy target triggered ability you control twice. You may choose new targets for the copies.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MISTER_FANTASTIC, "Mister Fantastic", "{2}{U}", &["Human", "Scientist", "Hero"], 2, 4)
.legendary()
.with_keywords(&[Keyword::Reach, Keyword::Vigilance])
.with_ability(Ability::triggered_if(
    Trigger::step_begins(Step::BeginningOfCombat, Who::You),
    Condition::happened_this_turn(EventFilter::cast(Who::You, noncreature_spell())),
    vec![],
    Effect::draw(1),
).with_text("At the beginning of combat on your turn, if you've cast a noncreature spell this turn, draw a card."))
.with_ability(Ability::activated(
    vec![mana("{R}{G}{W}{U}"), Cost::Tap],
    vec![TargetSpec::own_stack_ability(true)],
    Effect::seq(vec![
        Effect::CopyAbility { target: Objects::Target(0) },
        Effect::CopyAbility { target: Objects::Target(0) },
    ]),
).with_text("{R}{G}{W}{U}, {T}: Copy target triggered ability you control twice. You may choose new targets for the copies."))
}
