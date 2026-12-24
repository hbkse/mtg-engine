use crate::ids::NEVERMORE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::{EnterChoiceKind, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Nevermore: As this enchantment enters, choose a nonland card name.
// Spells with the chosen name can't be cast.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NEVERMORE, "Nevermore", "{1}{W}{W}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::NonlandCardName))
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().chosen_name(),
            casters: Who::Any,
        }))
}
