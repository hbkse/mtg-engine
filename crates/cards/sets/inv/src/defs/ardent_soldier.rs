use crate::ids::ARDENT_SOLDIER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ardent Soldier: Kicker {2}
// Vigilance
// If this creature was kicked, it enters with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARDENT_SOLDIER,
        "Ardent Soldier",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(Ability::kicker("{2}"))
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::Kicked),
    }))
}
