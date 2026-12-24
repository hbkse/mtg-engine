use crate::ids::PITHING_NEEDLE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Pithing Needle: As this artifact enters, choose a card name.
// Activated abilities of sources with the chosen name can't be activated unless they're mana abilities.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PITHING_NEEDLE, "Pithing Needle", "{1}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CardName))
        .with_ability(Ability::Static(
            StaticAbility::cant_be_activated(ObjectFilter::in_zone(FilterZone::Any).chosen_name())
                .except_mana_abilities(),
        ))
}
