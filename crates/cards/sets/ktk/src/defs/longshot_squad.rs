use crate::ids::LONGSHOT_SQUAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Longshot Squad: Outlast {1}{G} ({1}{G}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
// Each creature you control with a +1/+1 counter on it has reach. (A creature with reach can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LONGSHOT_SQUAD,
        "Longshot Squad",
        "{3}{G}",
        &["Dog", "Archer"],
        3,
        3,
    )
    .with_ability(Ability::outlast("{1}{G}"))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature()
            .you_control()
            .with_counter(CounterKind::PlusOnePlusOne),
        ability: Box::new(Ability::Keyword(Keyword::Reach)),
    }))
}
