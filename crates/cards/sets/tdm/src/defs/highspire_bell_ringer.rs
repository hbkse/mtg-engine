use crate::ids::HIGHSPIRE_BELL_RINGER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Highspire Bell-Ringer: Flying
// The second spell you cast each turn costs {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGHSPIRE_BELL_RINGER,
        "Highspire Bell-Ringer",
        "{2}{U}",
        &["Djinn", "Monk"],
        1,
        4,
    )
    .with_keywords(&[Flying])
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().nth_spell_this_turn(2),
        amount: 1,
        per: None,
    }))
}
