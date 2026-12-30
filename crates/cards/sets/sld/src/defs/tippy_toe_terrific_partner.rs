use crate::helpers::*;
use crate::ids::TIPPY_TOE_TERRIFIC_PARTNER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Tippy-Toe, Terrific Partner: If you would create one or more tokens, instead create those tokens plus an additional Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// At the beginning of your end step, if you gained life this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIPPY_TOE_TERRIFIC_PARTNER,
        "Tippy-Toe, Terrific Partner",
        "{3}{G}",
        &["Squirrel", "Hero"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::Any,
            what: Some(ObjectFilter::permanent().you_own()),
        },
        instead: Instead::AlsoCreateToken(Box::new(token("msc", token_ids::FOOD))),
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            gained_life_this_turn(),
            vec![],
            Effect::draw(1),
        )
        .with_text("At the beginning of your end step, if you gained life this turn, draw a card."),
    )
}
