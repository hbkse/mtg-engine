use crate::ids::FORIYSIAN_INTERCEPTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Foriysian Interceptor: Flash (You may cast this spell any time you could cast an instant.)
// Defender
// This creature can block an additional creature each combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORIYSIAN_INTERCEPTOR,
        "Foriysian Interceptor",
        "{3}{W}",
        &["Human", "Soldier"],
        0,
        5,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Defender])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::block_additional(1),
    }))
}
