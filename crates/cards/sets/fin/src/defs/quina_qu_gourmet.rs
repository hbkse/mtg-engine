use crate::helpers::*;
use crate::ids::QUINA_QU_GOURMET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Quina, Qu Gourmet: If one or more tokens would be created under your control, those tokens plus a 1/1 green Frog creature token are created instead.
// {2}, Sacrifice a Frog: Put a +1/+1 counter on Quina.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUINA_QU_GOURMET,
        "Quina, Qu Gourmet",
        "{2}{G}",
        &["Qu"],
        2,
        3,
    )
    .legendary()
    // Rules 614.1a, 111.1.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: None,
        },
        instead: Instead::AlsoCreateToken(Box::new(token("fin", token_ids::FROG))),
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().subtype("Frog")),
            ],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("{2}, Sacrifice a Frog: Put a +1/+1 counter on Quina."),
    )
}
