use crate::ids::ORCHARD_SPIRIT;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Orchard Spirit: This creature can't be blocked except by creatures with flying or reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORCHARD_SPIRIT,
        "Orchard Spirit",
        "{2}{G}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        // Rule 509.1b: a restriction on which creatures may block it.
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature()
                .without_keyword(Flying)
                .without_keyword(Reach),
        ),
    }))
}
