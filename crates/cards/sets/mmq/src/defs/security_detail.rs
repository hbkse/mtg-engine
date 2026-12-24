use crate::helpers::*;
use crate::ids::SECURITY_DETAIL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Security Detail: {W}{W}: Create a 1/1 white Soldier creature token. Activate only if you control no creatures and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SECURITY_DETAIL, "Security Detail", "{3}{W}").with_ability(
        // Rule 602.5b: both restrictions on activating it.
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            condition: Some(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(ObjectFilter::creature().you_control()),
                n: 1,
            }))),
            ..ActivatedAbility::new(
                vec![mana("{W}{W}")],
                vec![],
                Effect::create_tokens(token("mmq", token_ids::SOLDIER_1_1_WHITE), 1),
            )
        })
        .with_text("{W}{W}: Create a 1/1 white Soldier creature token. Activate only if you control no creatures and only once each turn."),
    )
}
