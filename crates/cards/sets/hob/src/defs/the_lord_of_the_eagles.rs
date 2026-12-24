use crate::ids::THE_LORD_OF_THE_EAGLES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::{Flash, Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Lord of the Eagles: Flash
// This spell costs {X} less to cast, where X is the total power of creatures you control with flying.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_LORD_OF_THE_EAGLES,
        "The Lord of the Eagles",
        "{7}{U}{U}",
        &["Bird", "Noble"],
        8,
        8,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(Ability::CostsLessBy(Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().you_control().with_keyword(Flying)),
        what: Aggregate::TotalPower,
    }))
    .with_keywords(&[Flying])
}
