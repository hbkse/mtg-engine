use crate::ids::AINOK_BOND_KIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Ainok Bond-Kin: Outlast {1}{W} ({1}{W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
// Each creature you control with a +1/+1 counter on it has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AINOK_BOND_KIN,
        "Ainok Bond-Kin",
        "{1}{W}",
        &["Dog", "Soldier"],
        2,
        1,
    )
    .with_ability(Ability::outlast("{1}{W}"))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature()
            .you_control()
            .with_counter(CounterKind::PlusOnePlusOne),
        ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
    }))
}
