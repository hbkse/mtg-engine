use crate::helpers::*;
use crate::ids::URTET_REMNANT_OF_MEMNARCH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Urtet, Remnant of Memnarch: Whenever you cast a Myr spell, create a 1/1 colorless Myr artifact creature token.
// At the beginning of combat on your turn, untap each Myr you control.
// {W}{U}{B}{R}{G}, {T}: Put three +1/+1 counters on each Myr you control. Activate only during your turn.
pub fn card() -> CardDefinition {
    let myr_you_control =
        || Objects::Matching(ObjectFilter::permanent().subtype("Myr").you_control());
    CardDefinition::creature(URTET_REMNANT_OF_MEMNARCH, "Urtet, Remnant of Memnarch", "{3}", &["Myr"], 2, 2)
.also_type(CardType::Artifact)
.legendary()
.with_ability(Ability::triggered(
    Trigger::you_cast(ObjectFilter::spell().subtype("Myr")),
    vec![],
    Effect::create_tokens(token("onc", token_ids::MYR_1_1_COLORLESS), 1),
).with_text("Whenever you cast a Myr spell, create a 1/1 colorless Myr artifact creature token."))
.with_ability(Ability::triggered(
    Trigger::step_begins(Step::BeginningOfCombat, Who::You),
    vec![],
    Effect::Untap(myr_you_control()),
).with_text("At the beginning of combat on your turn, untap each Myr you control."))
.with_ability(activated(
    vec![mana("{W}{U}{B}{R}{G}"), Cost::Tap],
    vec![],
    put_counters(myr_you_control(), CounterKind::PlusOnePlusOne, 3),
    false,
    false,
    Some(Condition::YourTurn),
).with_text("{W}{U}{B}{R}{G}, {T}: Put three +1/+1 counters on each Myr you control. Activate only during your turn."))
}
