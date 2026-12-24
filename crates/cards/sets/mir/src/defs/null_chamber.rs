use crate::ids::NULL_CHAMBER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Null Chamber: As this enchantment enters, you and an opponent each choose a card name other than a basic land card name.
// Spells with the chosen names can't be cast and lands with the chosen names can't be played.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NULL_CHAMBER, "Null Chamber", "{3}{W}")
        .with_supertype(Supertype::World)
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::NotBasicLandCardName,
        ))
        .with_ability(Ability::as_enters_opponent_chooses(
            EnterChoiceKind::SecondCardName,
        ))
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().chosen_name(),
            casters: Who::Any,
        }))
        .with_ability(Ability::Static(StaticAbility::cant_play_lands_matching(
            Who::Any,
            ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
        )))
}
