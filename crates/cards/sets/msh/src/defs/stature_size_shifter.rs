use crate::helpers::*;
use crate::ids::STATURE_SIZE_SHIFTER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Stature, Size Shifter: Stature can't be blocked if her power is 1 or less.
// Power-up — {X}{U}{U}: Put X +1/+1 counters on Stature. (Activate each power-up ability only once. Reduce the cost by her mana cost if she entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STATURE_SIZE_SHIFTER,
        "Stature, Size Shifter",
        "{U}",
        &["Human", "Hero"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self().max_power(1),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::power_up(
            vec![mana("{X}{U}{U}")],
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::X,
            },
        )
        .with_text("Power-up — {X}{U}{U}: Put X +1/+1 counters on Stature."),
    )
}
