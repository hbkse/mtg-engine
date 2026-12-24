use crate::ids::PATCHED_PLAYTHING;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Patched Plaything: Double strike
// This creature enters with two -1/-1 counters on it if you cast it from your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATCHED_PLAYTHING,
        "Patched Plaything",
        "{2}{W}",
        &["Toy"],
        4,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[DoubleStrike])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(2),
        condition: Some(Condition::CastFromHand),
    }))
}
