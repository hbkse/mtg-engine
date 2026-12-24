use crate::ids::PRISMATIC_WARD;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Prismatic Ward: Enchant creature
// As this Aura enters, choose a color.
// Prevent all damage that would be dealt to enchanted creature by sources of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PRISMATIC_WARD,
        "Prismatic Ward",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached()),
        to_player: None,
        // Rule 609.7c: a source of that color wherever it is.
        from: Some(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
        amount: Default::default(),
        then: None,
    }))
}
