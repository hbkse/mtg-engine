use crate::ids::RUNED_HALO;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Runed Halo: As this enchantment enters, choose a card name.
// You have protection from the chosen card name. (You can't be targeted, dealt damage, or enchanted by anything with that name.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RUNED_HALO, "Runed Halo", "{W}{W}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CardName))
        .with_ability(Ability::Static(StaticAbility::you_have(
            Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_name()),
        )))
}
