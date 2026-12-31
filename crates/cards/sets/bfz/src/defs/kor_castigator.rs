use crate::ids::KOR_CASTIGATOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Kor Castigator: This creature can't be blocked by Eldrazi Scions.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_CASTIGATOR,
        "Kor Castigator",
        "{1}{W}",
        &["Kor", "Wizard", "Ally"],
        3,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        // "Eldrazi Scions": creatures with both subtypes.
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::permanent()
                .subtype("Eldrazi")
                .with(Predicate::Subtype(vec!["Scion".into()])),
        ),
    }))
}
