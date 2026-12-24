use crate::ids::TUSKGUARD_CAPTAIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Tuskguard Captain: Outlast {G} ({G}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
// Each creature you control with a +1/+1 counter on it has trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TUSKGUARD_CAPTAIN,
        "Tuskguard Captain",
        "{2}{G}",
        &["Human", "Warrior"],
        2,
        3,
    )
    .with_ability(Ability::outlast("{G}"))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature()
            .you_control()
            .with_counter(CounterKind::PlusOnePlusOne),
        ability: Box::new(Ability::Keyword(Keyword::Trample)),
    }))
}
