use crate::helpers::*;
use crate::ids::NETHERGOYF;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::Together;

// Nethergoyf: Nethergoyf's power is equal to the number of card types among cards in your graveyard and its toughness is equal to that number plus 1.
// Escape—{2}{B}, Exile any number of other cards from your graveyard with four or more card types among them. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(NETHERGOYF, "Nethergoyf", "{B}", &["Lhurgoyf"], 0, 0)
        .star_pt(true, true)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: card_types_in_your_graveyard(),
                toughness: Amount::Plus(Box::new(card_types_in_your_graveyard()), 1),
            },
        ))
        .with_ability(Ability::escape_exiling_any_number(
            "{2}{B}",
            vec![Together::CardTypesAtLeast(4)],
        ))
}
