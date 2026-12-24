use crate::helpers::*;
use crate::ids::SHIFTING_WALL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Shifting Wall: Defender (This creature can't attack.)
// This creature enters with X +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIFTING_WALL, "Shifting Wall", "{X}", &["Wall"], 0, 0)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
}
