use crate::helpers::*;
use crate::ids::COUNCIL_OF_REEDS;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::turn::Step;

// Council of Reeds: The "legend rule" doesn't apply to creatures you control.
// At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a token that's a copy of Council of Reeds.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COUNCIL_OF_REEDS, "Council of Reeds", "{2}{U}", &["Human", "Scientist", "Hero"], 2, 2)
.legendary()
.with_ability(Ability::Static(StaticAbility::LegendRuleDoesntApply { filter: creatures_you_control() }))
.with_ability(Ability::triggered_if(
    Trigger::step_begins(Step::BeginningOfCombat, Who::You),
    Condition::happened_this_turn(EventFilter::cast(Who::You, noncreature_spell())),
    vec![],
    token_copy(Objects::This, CopyExceptions::default()),
).with_text("At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a token that's a copy of Council of Reeds."))
}
