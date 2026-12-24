use crate::ids::STONECOIL_SERPENT;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Stonecoil Serpent: Reach, trample, protection from multicolored
// This creature enters with X +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONECOIL_SERPENT,
        "Stonecoil Serpent",
        "{X}",
        &["Snake"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Reach, Trample])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).multicolored(),
    ))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
}
