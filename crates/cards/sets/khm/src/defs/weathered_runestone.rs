use crate::ids::WEATHERED_RUNESTONE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Weathered Runestone: Nonland permanent cards in graveyards and libraries can't enter the battlefield.
// Players can't cast spells from graveyards or libraries.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::artifact(WEATHERED_RUNESTONE, "Weathered Runestone", "{2}")
        .with_ability(Ability::Static(StaticAbility::cant_enter_battlefield(
            any()
                .any_type(&[
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Enchantment,
                    CardType::Planeswalker,
                    CardType::Battle,
                ])
                .any_of(vec![
                    ObjectFilter::card_in_graveyard(),
                    ObjectFilter::card_in_library(),
                ]),
        )))
        .with_ability(Ability::Static(StaticAbility::cant_cast_from(
            any().any_of(vec![
                ObjectFilter::card_in_graveyard(),
                ObjectFilter::card_in_library(),
            ]),
        )))
}
