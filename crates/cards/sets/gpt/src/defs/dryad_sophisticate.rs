use crate::ids::DRYAD_SOPHISTICATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Dryad Sophisticate: Nonbasic landwalk (This creature can't be blocked as long as defending player controls a nonbasic land.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRYAD_SOPHISTICATE,
        "Dryad Sophisticate",
        "{1}{G}",
        &["Dryad"],
        2,
        1,
    )
    // Rules 702.14a / 702.14c.
    .with_ability(Ability::landwalk(
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .not_supertype(Supertype::Basic),
    ))
}
