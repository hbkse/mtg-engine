use crate::ids::ABZAN_FALCONER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Abzan Falconer: Outlast {W} ({W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
// Each creature you control with a +1/+1 counter on it has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABZAN_FALCONER,
        "Abzan Falconer",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_ability(Ability::outlast("{W}"))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature()
            .you_control()
            .with_counter(CounterKind::PlusOnePlusOne),
        ability: Box::new(Ability::Keyword(Keyword::Flying)),
    }))
}
