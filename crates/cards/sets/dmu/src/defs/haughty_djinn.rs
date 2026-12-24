use crate::helpers::*;
use crate::ids::HAUGHTY_DJINN;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Haughty Djinn: Flying
// Haughty Djinn's power is equal to the number of instant and sorcery cards in your graveyard.
// Instant and sorcery spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAUGHTY_DJINN,
        "Haughty Djinn",
        "{1}{U}{U}",
        &["Djinn"],
        0,
        4,
    )
    .star_pt(true, false)
    .with_keywords(&[Flying])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(instant_or_sorcery_in_your_graveyard()),
            toughness: Amount::Fixed(4),
        },
    ))
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: instant_or_sorcery_spell(),
        amount: 1,
        per: None,
    }))
}
