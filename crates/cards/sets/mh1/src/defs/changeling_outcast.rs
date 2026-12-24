use crate::ids::CHANGELING_OUTCAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Changeling Outcast: Changeling (This card is every creature type.)
// This creature can't block and can't be blocked.
pub fn card() -> CardDefinition {
    let this = |restriction| {
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction,
        })
    };
    CardDefinition::creature(
        CHANGELING_OUTCAST,
        "Changeling Outcast",
        "{B}",
        &["Shapeshifter"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Changeling])
    .with_ability(this(Restriction::CantBlock))
    .with_ability(this(Restriction::CantBeBlocked))
}
