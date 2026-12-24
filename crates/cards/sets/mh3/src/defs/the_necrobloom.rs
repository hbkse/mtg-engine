use crate::helpers::{landfall, token};
use crate::ids::THE_NECROBLOOM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Necrobloom: Landfall — Whenever a land you control enters, create a 0/1 green Plant creature token. If you control seven or more lands with different names, create a 2/2 black Zombie creature token instead.
// Land cards in your graveyard have dredge 2. (You may return a land card from your graveyard to your hand and mill two cards instead of drawing a card.)
pub fn card() -> CardDefinition {
    let lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::creature(THE_NECROBLOOM, "The Necrobloom", "{1}{W}{B}{G}", &["Plant"], 2, 7)
        .legendary()
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                // Judged as it resolves (608.2c): "instead", not an
                // intervening "if".
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(lands()),
                            what: Aggregate::DistinctNames,
                        },
                        n: 7,
                    },
                    Effect::create_tokens(token("mh3", token_ids::ZOMBIE_2_2_BLACK), 1),
                    Effect::create_tokens(token("mh3", token_ids::PLANT_0_1_GREEN), 1),
                ),
            )
            .with_text("Landfall — Whenever a land you control enters, create a 0/1 green Plant creature token. If you control seven or more lands with different names, create a 2/2 black Zombie creature token instead."),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Land),
            ability: Box::new(Ability::dredge(2)),
        }))
}
