use crate::ids::GRAFDIGGERS_CAGE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Grafdigger's Cage: Creature cards in graveyards and libraries can't enter the battlefield.
// Players can't cast spells from graveyards or libraries.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GRAFDIGGERS_CAGE, "Grafdigger's Cage", "{1}")
        .with_ability(Ability::Static(StaticAbility::cant_enter_battlefield(
            ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                .with_type(CardType::Creature)
                .any_of(vec![
                    ObjectFilter::card_in_graveyard(),
                    ObjectFilter::card_in_library(),
                ]),
        )))
        .with_ability(Ability::Static(StaticAbility::cant_cast_from(
            ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any).any_of(vec![
                ObjectFilter::card_in_graveyard(),
                ObjectFilter::card_in_library(),
            ]),
        )))
}
