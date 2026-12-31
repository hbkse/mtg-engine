use crate::helpers::*;
use crate::ids::POLLYWOG_SYMBIOTE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pollywog Symbiote: Each creature spell you cast costs {1} less to cast if it has mutate.
// Whenever you cast a creature spell, if it has mutate, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POLLYWOG_SYMBIOTE,
        "Pollywog Symbiote",
        "{1}{U}",
        &["Frog"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .with_type(CardType::Creature)
            .with_keyword_ability(KeywordAbility::Mutate, true),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::spell().with_keyword_ability(KeywordAbility::Mutate, true),
            },
            vec![],
            draw_then_discard(1, 1),
        )
        .with_text("Whenever you cast a creature spell, if it has mutate, draw a card, then discard a card."),
    )
}
