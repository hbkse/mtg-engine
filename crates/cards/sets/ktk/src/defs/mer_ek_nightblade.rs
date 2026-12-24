use crate::ids::MER_EK_NIGHTBLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Mer-Ek Nightblade: Outlast {B} ({B}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
// Each creature you control with a +1/+1 counter on it has deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MER_EK_NIGHTBLADE,
        "Mer-Ek Nightblade",
        "{3}{B}",
        &["Orc", "Assassin"],
        2,
        3,
    )
    .with_ability(Ability::outlast("{B}"))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature()
            .you_control()
            .with_counter(CounterKind::PlusOnePlusOne),
        ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
    }))
}
