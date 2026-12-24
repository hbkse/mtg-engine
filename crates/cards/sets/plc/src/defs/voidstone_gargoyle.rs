use crate::ids::VOIDSTONE_GARGOYLE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Voidstone Gargoyle: Flying
// As this creature enters, choose a nonland card name.
// Spells with the chosen name can't be cast.
// Activated abilities of sources with the chosen name can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOIDSTONE_GARGOYLE,
        "Voidstone Gargoyle",
        "{3}{W}{W}",
        &["Gargoyle"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::NonlandCardName))
    .with_ability(Ability::Static(StaticAbility::CantBeCast {
        spells: ObjectFilter::spell().chosen_name(),
    }))
    // Mana abilities included (unlike Pithing Needle).
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
    )))
}
