use crate::helpers::*;
use crate::ids::REVENANT;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Revenant: Flying
// Revenant's power and toughness are each equal to the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    let creature_cards = || count(creature_card_in_your_graveyard());
    CardDefinition::creature(REVENANT, "Revenant", "{4}{B}", &["Spirit"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Flying])
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: creature_cards(),
                toughness: creature_cards(),
            },
        ))
}
