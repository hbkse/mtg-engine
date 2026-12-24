use crate::helpers::*;
use crate::ids::LAND_GRANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Land Grant: If you have no land cards in hand, you may reveal your hand rather than pay this spell's mana cost.
// Search your library for a Forest card, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAND_GRANT, "Land Grant", "{1}{G}")
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: Some(Condition::AmountEquals {
                amount: count(
                    ObjectFilter::card_in_hand()
                        .you_own()
                        .with_type(CardType::Land),
                ),
                n: 0,
            }),
            additional: vec![Cost::RevealHand],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Forest"),
                1,
                CardDestination::Hand,
            ),
        )
}
