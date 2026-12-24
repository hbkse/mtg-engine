use crate::helpers::*;
use crate::ids::JEDIT_OJANEN_MERCENARY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Jedit Ojanen, Mercenary: Whenever Jedit Ojanen or another legendary creature you control enters, you may pay {G}. If you do, create a 2/2 green Cat Warrior creature token with forestwalk. (It can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JEDIT_OJANEN_MERCENARY,
        "Jedit Ojanen, Mercenary",
        "{1}{W}{U}",
        &["Cat", "Mercenary"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control().supertype(Supertype::Legendary),
            ])),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("dmu", token_ids::CAT_WARRIOR_2_2_GREEN),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever Jedit Ojanen or another legendary creature you control enters, you may pay {G}. If you do, create a 2/2 green Cat Warrior creature token with forestwalk."),
    )
}
