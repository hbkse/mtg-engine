use crate::ids::GOBLIN_BOARDERS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Goblin Boarders: Raid — This creature enters with a +1/+1 counter on it if you attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_BOARDERS,
        "Goblin Boarders",
        "{2}{R}",
        &["Goblin", "Pirate"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::you_attacked_this_turn()),
    }))
}
