use crate::helpers::*;
use crate::ids::HAMMER_MAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hammer Mage: {X}{R}, {T}, Discard a card: Destroy all artifacts with mana value X or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAMMER_MAGE,
        "Hammer Mage",
        "{1}{R}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}{R}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .max_mana_value_amount(Amount::X),
            )),
        )
        .with_text("{X}{R}, {T}, Discard a card: Destroy all artifacts with mana value X or less."),
    )
}
