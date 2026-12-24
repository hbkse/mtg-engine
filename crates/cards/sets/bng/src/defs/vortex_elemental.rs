use crate::helpers::*;
use crate::ids::VORTEX_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Vortex Elemental: {U}: Put this creature and each creature blocking or blocked by it on top of their owners' libraries, then those players shuffle.
// {3}{U}{U}: Target creature blocks this creature this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VORTEX_ELEMENTAL,
        "Vortex Elemental",
        "{U}",
        &["Elemental"],
        0,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::creature().any_of(vec![
                    ObjectFilter::creature().in_combat_with_source(),
                    ObjectFilter::creature().this(),
                ])),
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("{U}: Put this creature and each creature blocking or blocked by it on top of their owners' libraries, then those players shuffle."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}{U}")],
            vec![TargetSpec::creature()],
            Effect::must_block(Objects::Target(0), Objects::This),
        )
        .with_text("{3}{U}{U}: Target creature blocks this creature this turn if able."),
    )
}
