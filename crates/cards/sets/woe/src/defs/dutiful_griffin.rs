use crate::helpers::*;
use crate::ids::DUTIFUL_GRIFFIN;
use mtg_engine_core::ability::{Cost, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dutiful Griffin: Flying
// {2}{W}, Sacrifice two enchantments: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUTIFUL_GRIFFIN,
        "Dutiful Griffin",
        "{3}{W}{W}",
        &["Griffin"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(graveyard_ability(
        vec![
            mana("{2}{W}"),
            Cost::sacrifice_permanents(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
                2,
                vec![],
            ),
        ],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}{W}, Sacrifice two enchantments: Return this card from your graveyard to your hand.",
    ))
}
