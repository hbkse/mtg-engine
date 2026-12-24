use crate::helpers::*;
use crate::ids::SOULS_OF_THE_LOST;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Souls of the Lost: As an additional cost to cast this spell, discard a card or sacrifice a permanent.
// Fathomless descent — Souls of the Lost's power is equal to the number of permanent cards in your graveyard and its toughness is equal to that number plus 1.
pub fn card() -> CardDefinition {
    let permanent_cards = || count(permanent_card(FilterZone::Graveyard).you_control());
    CardDefinition::creature(
        SOULS_OF_THE_LOST,
        "Souls of the Lost",
        "{1}{B}",
        &["Spirit"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::AdditionalCost(Cost::SacrificeOrDiscard {
        sacrifice: ObjectFilter::permanent().you_control(),
        discard: ObjectFilter::card_in_hand(),
    }))
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: permanent_cards(),
            toughness: Amount::Plus(Box::new(permanent_cards()), 1),
        },
    ))
}
