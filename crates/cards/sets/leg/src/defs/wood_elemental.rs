use crate::ids::WOOD_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wood Elemental: As this creature enters, sacrifice any number of untapped Forests.
// Wood Elemental's power and toughness are each equal to the number of Forests sacrificed as it entered.
pub fn card() -> CardDefinition {
    let sacrificed = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Devoured(ObjectFilter::in_zone(FilterZone::Any)),
    };
    CardDefinition::creature(
        WOOD_ELEMENTAL,
        "Wood Elemental",
        "{3}{G}",
        &["Elemental"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::as_enters_sacrifice(
        ObjectFilter::permanent().subtype("Forest").tapped(false),
        0,
    ))
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: sacrificed(),
            toughness: sacrificed(),
        },
    ))
}
