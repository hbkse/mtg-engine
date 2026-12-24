use crate::helpers::*;
use crate::ids::NIGHT_SOIL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, Together};

// Night Soil: {1}, Exile two creature cards from a single graveyard: Create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NIGHT_SOIL, "Night Soil", "{G}{G}").with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::ExileAnyNumber {
                    filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    together: vec![
                        Together::AtLeast(Amount::Fixed(2)),
                        Together::AtMost(Amount::Fixed(2)),
                        Together::SameOwner,
                    ],
                },
            ],
            vec![],
            Effect::create_tokens(token("dom", token_ids::SAPROLING), 1),
        )
        .with_text("{1}, Exile two creature cards from a single graveyard: Create a 1/1 green Saproling creature token."),
    )
}
