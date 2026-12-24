use crate::ids::RECKLESS_IMP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Reckless Imp: Flying
// This creature can't block.
// Dash {1}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RECKLESS_IMP, "Reckless Imp", "{2}{B}", &["Imp"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        // Rule 509.1b: a restriction on blocking.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .dash("{1}{B}")
}
