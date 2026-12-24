use crate::helpers::*;
use crate::ids::LHURGOYF;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Lhurgoyf: Lhurgoyf's power is equal to the number of creature cards in all graveyards and its toughness is equal to that number plus 1.
pub fn card() -> CardDefinition {
    let creature_cards = || count(ObjectFilter::card_in_graveyard().with_type(CardType::Creature));
    CardDefinition::creature(LHURGOYF, "Lhurgoyf", "{2}{G}{G}", &["Lhurgoyf"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: creature_cards(),
                toughness: Amount::Plus(Box::new(creature_cards()), 1),
            },
        ))
}
