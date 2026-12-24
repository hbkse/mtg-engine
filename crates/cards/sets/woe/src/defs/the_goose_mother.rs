use crate::helpers::*;
use crate::ids::THE_GOOSE_MOTHER;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// The Goose Mother: Flying
// The Goose Mother enters with X +1/+1 counters on it.
// When The Goose Mother enters, create half X Food tokens, rounded up.
// Whenever The Goose Mother attacks, you may sacrifice a Food. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_GOOSE_MOTHER,
        "The Goose Mother",
        "{X}{G}{U}",
        &["Bird", "Hydra"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("woe", token_ids::FOOD),
            Amount::Half {
                of: Box::new(Amount::X),
                round_up: true,
            },
        ))
        .with_text("When The Goose Mother enters, create half X Food tokens, rounded up."),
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
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text(
            "Whenever The Goose Mother attacks, you may sacrifice a Food. If you do, draw a card.",
        ),
    )
}
