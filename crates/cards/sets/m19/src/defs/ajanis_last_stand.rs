use crate::helpers::*;
use crate::ids::AJANIS_LAST_STAND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::target::ObjectFilter;

// Ajani's Last Stand: Whenever a creature or planeswalker you control dies, you may sacrifice this enchantment. If you do, create a 4/4 white Avatar creature token with flying.
// When a spell or ability an opponent controls causes you to discard this card, if you control a Plains, create a 4/4 white Avatar creature token with flying.
pub fn card() -> CardDefinition {
    let avatar = || Effect::create_tokens(token("m19", token_ids::AVATAR_4_4_WHITE), 1);
    CardDefinition::enchantment(AJANIS_LAST_STAND, "Ajani's Last Stand", "{2}{W}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Planeswalker])
                        .you_control(),
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::attached_self(),
                    },
                    then: Some(Box::new(avatar())),
                    otherwise: None,
                },
            )
            .with_text("Whenever a creature or planeswalker you control dies, you may sacrifice this enchantment. If you do, create a 4/4 white Avatar creature token with flying."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::DiscardThisCausedBy(Who::Opponent),
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::permanent().subtype("Plains").you_control(),
                        ),
                        what: Aggregate::Count,
                    },
                    n: 1,
                },
                vec![],
                avatar(),
            )
            .with_text("When a spell or ability an opponent controls causes you to discard this card, if you control a Plains, create a 4/4 white Avatar creature token with flying."),
        )
}
