use crate::ids::MIRRAN_SAFEHOUSE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Mirran Safehouse: As long as this artifact is on the battlefield, it has all activated abilities of all land cards in all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIRRAN_SAFEHOUSE, "Mirran Safehouse", "{3}")
        // Rule 613.1f: an ability-adding effect; land cards in every
        // player's graveyard.
        .with_ability(Ability::Static(StaticAbility::has_abilities_of(
            ObjectFilter::card_in_graveyard().with_type(CardType::Land),
            false,
        )))
}
