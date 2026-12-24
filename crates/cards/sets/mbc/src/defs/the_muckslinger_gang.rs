use crate::helpers::*;
use crate::ids::THE_MUCKSLINGER_GANG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Muckslinger Gang: Each other creature you control gets +3/+3 as long as it's not attacking or blocking.
// Creature spells you control and creature cards you own in any zone other than the battlefield or the stack get +3/+3.
pub fn card() -> CardDefinition {
    // One static ability for each place the objects can be.
    let bigger = |filter: ObjectFilter| Ability::anthem(filter, 3, 3);
    let yours = |zone: FilterZone| {
        ObjectFilter::in_zone(zone)
            .with_type(CardType::Creature)
            .you_own()
    };
    CardDefinition::creature(
        THE_MUCKSLINGER_GANG,
        "The Muckslinger Gang",
        "{1}{B}{R}{G}",
        &["Goblin", "Lizard", "Beast"],
        3,
        3,
    )
    .legendary()
    .with_ability(bigger(
        creatures_you_control()
            .other()
            .except(ObjectFilter::creature().attacking())
            .except(ObjectFilter::creature().is_blocking()),
    ))
    .with_ability(bigger(
        ObjectFilter::spell()
            .with_type(CardType::Creature)
            .you_control(),
    ))
    .with_ability(bigger(yours(FilterZone::Hand)))
    .with_ability(bigger(yours(FilterZone::Library)))
    .with_ability(bigger(yours(FilterZone::Graveyard)))
    .with_ability(bigger(yours(FilterZone::Exile)))
}
