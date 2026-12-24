use crate::ids::SLIVER_HIVELORD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sliver Hivelord: Sliver creatures you control have indestructible. (Damage and effects that say "destroy" don't destroy them.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLIVER_HIVELORD,
        "Sliver Hivelord",
        "{W}{U}{B}{R}{G}",
        &["Sliver"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Sliver").you_control(),
        Keyword::Indestructible,
    ))
}
