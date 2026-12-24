use crate::helpers::*;
use crate::ids::GATHAN_RAIDERS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Gathan Raiders: Hellbent — This creature gets +2/+2 as long as you have no cards in hand.
// Morph—Discard a card. (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GATHAN_RAIDERS,
        "Gathan Raiders",
        "{3}{R}{R}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_hand().you_control()),
            n: 1,
        })),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(Ability::morph_with(vec![Cost::DiscardCard]))
}
