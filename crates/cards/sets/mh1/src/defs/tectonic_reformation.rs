use crate::helpers::*;
use crate::ids::TECTONIC_REFORMATION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Tectonic Reformation: Each land card in your hand has cycling {R}.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TECTONIC_REFORMATION, "Tectonic Reformation", "{1}{R}")
        // Rule 702.29a: cycling functions from the hand.
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_hand()
                .you_own()
                .with_type(CardType::Land),
            ability: Box::new(Ability::cycling("{R}")),
        }))
        .with_ability(Ability::cycling("{2}"))
}
