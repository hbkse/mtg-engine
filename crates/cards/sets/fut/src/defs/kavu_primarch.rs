use crate::ids::KAVU_PRIMARCH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Kavu Primarch: Kicker {4} (You may pay an additional {4} as you cast this spell.)
// Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// If this creature was kicked, it enters with four +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAVU_PRIMARCH, "Kavu Primarch", "{3}{G}", &["Kavu"], 3, 3)
        .with_ability(Ability::kicker("{4}"))
        .with_keywords(&[Keyword::Convoke])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(4),
            condition: Some(Condition::Kicked),
        }))
}
