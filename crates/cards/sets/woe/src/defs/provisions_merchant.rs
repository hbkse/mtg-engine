use crate::helpers::*;
use crate::ids::PROVISIONS_MERCHANT;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Provisions Merchant: When this creature enters, create a Food token.
// Whenever this creature attacks, you may sacrifice a Food. If you do, attacking creatures get +1/+1 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROVISIONS_MERCHANT,
        "Provisions Merchant",
        "{2}{G}{G}",
        &["Beast", "Peasant"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("woe", token_ids::FOOD), 1))
            .with_text("When this creature enters, create a Food token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().subtype("Food").you_control(),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Matching(ObjectFilter::creature().attacking()),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(1),
                    },
                    Effect::gain_keyword(
                        Objects::Matching(ObjectFilter::creature().attacking()),
                        Trample,
                    ),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may sacrifice a Food. If you do, attacking creatures get +1/+1 and gain trample until end of turn."),
    )
}
