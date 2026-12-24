use crate::ids::SKYSEERS_CHARIOT;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Skyseer's Chariot: Flying
// As this Vehicle enters, choose a nonland card name.
// Activated abilities of sources with the chosen name cost {2} more to activate.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKYSEERS_CHARIOT, "Skyseer's Chariot", "{1}{W}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::NonlandCardName))
        .with_ability(Ability::Static(StaticAbility::activation_cost_increase(
            ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
            "{2}",
        )))
        .with_ability(Ability::crew(2))
}
