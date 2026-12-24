use crate::ids::FRILLED_SPARKSHOOTER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Frilled Sparkshooter: Reach, menace
// This creature enters with a +1/+1 counter on it if an opponent lost life this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRILLED_SPARKSHOOTER,
        "Frilled Sparkshooter",
        "{3}{R}",
        &["Lizard", "Archer"],
        3,
        3,
    )
    .with_keywords(&[Reach, Menace])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: 1.into(),
        condition: Some(Condition::opponent_lost_life_this_turn()),
    }))
}
