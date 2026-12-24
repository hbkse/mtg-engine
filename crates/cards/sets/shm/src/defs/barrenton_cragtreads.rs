use crate::ids::BARRENTON_CRAGTREADS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Barrenton Cragtreads: This creature can't be blocked by red creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARRENTON_CRAGTREADS,
        "Barrenton Cragtreads",
        "{2}{W/U}{W/U}",
        &["Kithkin", "Scout"],
        3,
        3,
    )
    // Rule 509.1b: a blocking restriction.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(Color::Red)),
    }))
}
