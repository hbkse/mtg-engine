use crate::ids::UNCLE_IROH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Uncle Iroh: Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
// Lesson spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNCLE_IROH,
        "Uncle Iroh",
        "{1}{R/G}{R/G}",
        &["Human", "Noble", "Ally"],
        4,
        2,
    )
    .legendary()
    .with_ability(Ability::firebending(1))
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Lesson"),
        amount: 1,
        per: None,
    }))
}
