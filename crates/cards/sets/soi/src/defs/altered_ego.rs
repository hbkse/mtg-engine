use crate::ids::ALTERED_EGO;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Altered Ego: This spell can't be countered.
// You may have this creature enter as a copy of any creature on the battlefield, except it enters with X additional +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALTERED_EGO,
        "Altered Ego",
        "{X}{2}{G}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    // Rule 101.2: it can't be countered.
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    // Rules 707.9e / 107.3m: X is the spell's.
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions::default().entering_with(
            mtg_engine_core::object::CounterKind::PlusOnePlusOne,
            Amount::X,
        ),
        then: None,
    }))
}
