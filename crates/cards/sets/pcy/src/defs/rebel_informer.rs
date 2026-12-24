use crate::helpers::*;
use crate::ids::REBEL_INFORMER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::Color::White;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Rebel Informer: This creature can't be the target of white spells or abilities from white sources.
// {3}: Put target nontoken Rebel on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REBEL_INFORMER,
        "Rebel Informer",
        "{2}{B}",
        &["Human", "Mercenary", "Rebel"],
        1,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached_self(),
        spells: Some(ObjectFilter::spell().color(White)),
        abilities: Some(ObjectFilter::in_zone(FilterZone::Any).color(White)),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Rebel").token(false),
            )],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("{3}: Put target nontoken Rebel on the bottom of its owner's library."),
    )
}
