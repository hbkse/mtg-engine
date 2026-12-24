use crate::ids::RIGGING_RUNNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Rigging Runner: First strike
// Raid — This creature enters with a +1/+1 counter on it if you attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIGGING_RUNNER,
        "Rigging Runner",
        "{R}",
        &["Goblin", "Pirate"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::you_attacked_this_turn()),
    }))
}
