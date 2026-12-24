use crate::ids::PHYREXIAN_REVOKER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Phyrexian Revoker: As this creature enters, choose a nonland card name.
// Activated abilities of sources with the chosen name can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_REVOKER,
        "Phyrexian Revoker",
        "{2}",
        &["Phyrexian", "Horror"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::NonlandCardName))
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
    )))
}
