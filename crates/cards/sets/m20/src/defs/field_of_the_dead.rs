use crate::helpers::*;
use crate::ids::FIELD_OF_THE_DEAD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Field of the Dead: This land enters tapped.
// {T}: Add {C}.
// Whenever this land or another land you control enters, if you control seven or more lands with different names, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    let lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::land(FIELD_OF_THE_DEAD, "Field of the Dead")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            // Rule 603.4: an intervening "if".
            Ability::triggered_if(
                Trigger::enters(this_or(lands())),
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(lands()),
                        what: Aggregate::DistinctNames,
                    },
                    n: 7,
                },
                vec![],
                Effect::create_tokens(token("m20", token_ids::ZOMBIE_2_2_BLACK), 1),
            )
            .with_text("Whenever this land or another land you control enters, if you control seven or more lands with different names, create a 2/2 black Zombie creature token."),
        )
}
