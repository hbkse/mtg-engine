use crate::ids::LOCKET_OF_YESTERDAYS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Locket of Yesterdays: Spells you cast cost {1} less to cast for each card with the same name as that spell in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LOCKET_OF_YESTERDAYS, "Locket of Yesterdays", "{1}").with_ability(
        Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell(),
            amount: 1,
            // Rule 611.3a: "that spell" is the spell whose cost it reduces.
            per: Some(ObjectFilter::card_in_graveyard().you_own().shares(
                SharedQuality::Name,
                ObjectFilter::in_zone(FilterZone::Any).affected(),
            )),
        }),
    )
}
