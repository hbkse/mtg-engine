use crate::helpers::*;
use crate::ids::MERCENARY_INFORMER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::Color::Black;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Mercenary Informer: This creature can't be the target of black spells or abilities from black sources.
// {2}{W}: Put target nontoken Mercenary on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCENARY_INFORMER,
        "Mercenary Informer",
        "{2}{W}",
        &["Human", "Rebel", "Mercenary"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached_self(),
        spells: Some(ObjectFilter::spell().color(Black)),
        abilities: Some(ObjectFilter::in_zone(FilterZone::Any).color(Black)),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Mercenary")
                    .with(Predicate::Not(Box::new(Predicate::Token))),
            )],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("{2}{W}: Put target nontoken Mercenary on the bottom of its owner's library."),
    )
}
